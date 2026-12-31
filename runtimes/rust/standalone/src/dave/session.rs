// 📌 DAVEセッション状態機械（音声ゲートウェイop 21〜31）
// 💡 MLSグループ・提案キャッシュ・pending commit・transition・
// 💡 フレーム用ratchetを保持し、送信すべきJSON/バイナリを返す
// 💡 音声トランスポート（WebSocket・UDP/RTP・Opus）への配線は
// 💡 cli_sidecar_voice.rs が担う。実Discordとの相互運用は未確認

use super::crypto::p256_public_key;
use super::frame::{
    epoch_authenticator_code, FrameCodec, FrameDecryptor,
    FrameEncryptor, SILENCE_PACKET,
};
use super::mls::{
    create_key_package, AuthenticatedContent, ExternalSender,
    KeyPackage, MlsGroup, Proposal, Reader,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

// 💡 DAVEプロトコル版
pub(crate) const DAVE_PROTOCOL_VERSION: u64 = 1;
// 💡 旧epochの受信鍵を保持する時間（ミリ秒）
const OLD_EPOCH_RETENTION_MS: u64 = 10_000;

// 📌 ゲートウェイへ送るアクション
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DaveAction {
    Json(Value),
    Binary(Vec<u8>),
}

// 💡 参加待ちKeyPackage
struct PendingKeyPackage {
    key_package: KeyPackage,
    init_secret: Vec<u8>,
    leaf_secret: Vec<u8>,
}

// 💡 自分が作ったpending commit
struct PendingCommit {
    commit_message: Vec<u8>,
    pending_group: MlsGroup,
    references: Vec<Vec<u8>>,
}

// 💡 execute待ちtransition
struct PendingTransition {
    transition_id: u16,
    group: Option<MlsGroup>,
    own_removed: bool,
}

// 💡 旧epochの受信ratchet
struct OldEpochDecryptors {
    expires_at_ms: u64,
    decryptors: HashMap<u64, FrameDecryptor>,
}

// 📌 DAVEセッション
pub(crate) struct DaveSession {
    user_id: u64,
    group_id: Vec<u8>,
    signature_secret: Vec<u8>,
    external_sender: Option<ExternalSender>,
    group: Option<MlsGroup>,
    pending_key_package: Option<PendingKeyPackage>,
    pending_commit: Option<PendingCommit>,
    pending_transition: Option<PendingTransition>,
    prepared_transition_id: Option<u16>,
    expected_members: HashSet<u64>,
    encryptor: Option<FrameEncryptor>,
    decryptors: HashMap<u64, FrameDecryptor>,
    old_decryptors: Vec<OldEpochDecryptors>,
    protocol_version: Option<u64>,
}

// 💡 現在時刻（ミリ秒）
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

// 💡 JSONの数値・文字列からu64を取り出す
fn value_u64(value: Option<&Value>) -> Option<u64> {
    match value {
        Some(Value::Number(number)) => number.as_u64(),
        Some(Value::String(text)) => text.parse::<u64>().ok(),
        _ => None,
    }
}

// 💡 op 26のKeyPackageメッセージを組み立てる
pub(crate) fn build_key_package_message(
    key_package: &KeyPackage,
) -> Vec<u8> {
    let mut out = vec![26u8];
    out.extend_from_slice(&key_package.encode_mls_message());
    out
}

// 💡 op 26のKeyPackageメッセージを読む
pub(crate) fn parse_key_package_message(
    bytes: &[u8],
) -> Result<KeyPackage, String> {
    if bytes.first() != Some(&26) {
        return Err("op 26のKeyPackageメッセージではありません。".to_string());
    }
    let mut reader = Reader::new(&bytes[1..]);
    let version = reader.u16()?;
    let wire_format = reader.u16()?;
    if version != 1 || wire_format != 5 {
        return Err(
            "KeyPackageメッセージのMLS版・wire formatが不正です。"
                .to_string(),
        );
    }
    let key_package = KeyPackage::read(&mut reader)?;
    reader.ensure_done("KeyPackageメッセージ")?;
    key_package.validate()?;
    Ok(key_package)
}

// 💡 op 28のcommit+welcomeを分ける
pub(crate) fn parse_commit_welcome(
    bytes: &[u8],
) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    if bytes.first() != Some(&28) {
        return Err("op 28のcommit/welcomeメッセージではありません。".to_string());
    }
    let (_, consumed) =
        AuthenticatedContent::decode_mls_message_prefix(&bytes[1..])?;
    let commit_message = bytes[1..1 + consumed].to_vec();
    let rest = &bytes[1 + consumed..];
    let welcome = if rest.is_empty() {
        None
    } else {
        Some(rest.to_vec())
    };
    Ok((commit_message, welcome))
}

impl DaveSession {
    // 💡 新規セッション（group_idはチャンネルIDの8バイトBE）
    pub(crate) fn new(
        user_id: u64,
        channel_id: u64,
        signature_secret: Vec<u8>,
    ) -> Result<DaveSession, String> {
        p256_public_key(&signature_secret)?;
        Ok(DaveSession {
            user_id,
            group_id: channel_id.to_be_bytes().to_vec(),
            signature_secret,
            external_sender: None,
            group: None,
            pending_key_package: None,
            pending_commit: None,
            pending_transition: None,
            prepared_transition_id: None,
            expected_members: HashSet::new(),
            encryptor: None,
            decryptors: HashMap::new(),
            old_decryptors: Vec::new(),
            protocol_version: None,
        })
    }

    // 💡 identifyへ足すDAVE項目
    pub(crate) fn identify_fields() -> Value {
        json!({ "max_dave_protocol_version": DAVE_PROTOCOL_VERSION })
    }

    // 💡 sidecar統合用の状態（transport配線済みを明示する）
    pub(crate) fn status(&self) -> Value {
        json!({
            "dave_core_implemented": true,
            "dave_transport_wired": true,
            "dave_protocol_version": self.protocol_version,
            "epoch": self.group.as_ref().map(|group| group.epoch),
            "members": self.members(),
        })
    }

    // 💡 現在のepoch（グループがなければNone）
    pub(crate) fn epoch(&self) -> Option<u64> {
        self.group.as_ref().map(|group| group.epoch)
    }

    // 💡 現在のメンバー一覧（ユーザーID）
    pub(crate) fn members(&self) -> Vec<u64> {
        self.group
            .as_ref()
            .map(|group| {
                group
                    .members()
                    .into_iter()
                    .map(|(_, user_id)| user_id)
                    .collect()
            })
            .unwrap_or_default()
    }

    // 💡 epoch authenticatorの表示用コード
    pub(crate) fn epoch_authenticator_code(
        &self,
    ) -> Option<Result<String, String>> {
        self.group.as_ref().map(|group| {
            epoch_authenticator_code(group.epoch_authenticator())
        })
    }

    // 💡 状態をリセットする（external senderと期待メンバーは残す）
    fn reset_state(&mut self) {
        self.group = None;
        self.pending_key_package = None;
        self.pending_commit = None;
        self.pending_transition = None;
        self.prepared_transition_id = None;
        self.encryptor = None;
        self.decryptors.clear();
        self.old_decryptors.clear();
    }

    // 💡 単独グループを作りKeyPackage送信アクションを返す
    fn create_solo_and_key_package(
        &mut self,
    ) -> Result<Vec<DaveAction>, String> {
        let external_sender = match &self.external_sender {
            Some(sender) => sender.clone(),
            None => return Ok(vec![]),
        };
        self.group = Some(MlsGroup::create(
            self.group_id.clone(),
            self.user_id,
            self.signature_secret.clone(),
            external_sender,
        )?);
        let (key_package, init_secret, leaf_secret) =
            create_key_package(self.user_id, &self.signature_secret)?;
        let message = build_key_package_message(&key_package);
        self.pending_key_package = Some(PendingKeyPackage {
            key_package,
            init_secret,
            leaf_secret,
        });
        self.rebuild_ratchets()?;
        Ok(vec![DaveAction::Binary(message)])
    }

    // 💡 リセットして単独グループとKeyPackageを作り直す
    fn reset_and_rejoin(&mut self) -> Result<Vec<DaveAction>, String> {
        self.reset_state();
        self.create_solo_and_key_package()
    }

    // 💡 現在のグループからフレーム用ratchetを作り直す
    fn rebuild_ratchets(&mut self) -> Result<(), String> {
        self.encryptor = None;
        self.decryptors.clear();
        if let Some(group) = &self.group {
            let own_secret = group.export_secret(
                "Discord Secure Frames v0",
                &self.user_id.to_le_bytes(),
                16,
            )?;
            self.encryptor = Some(FrameEncryptor::new(&own_secret)?);
            for (_, member_id) in group.members() {
                if member_id == self.user_id {
                    continue;
                }
                let secret = group.export_secret(
                    "Discord Secure Frames v0",
                    &member_id.to_le_bytes(),
                    16,
                )?;
                self.decryptors
                    .insert(member_id, FrameDecryptor::new(&secret)?);
            }
        }
        Ok(())
    }

    // 💡 条件がそろえば全提案参照でcommitを作る
    fn maybe_create_commit(
        &mut self,
    ) -> Result<Vec<DaveAction>, String> {
        if self.pending_commit.is_some()
            || self.pending_transition.is_some()
        {
            return Ok(vec![]);
        }
        let group = match &self.group {
            Some(group) => group,
            None => return Ok(vec![]),
        };
        let references = group.proposal_references();
        if references.is_empty() {
            return Ok(vec![]);
        }
        // 💡 自分へのAdd・Removeではcommitを作らない
        for reference in &references {
            match group.cached_proposal(reference) {
                Some(Proposal::Add(key_package))
                    if key_package.leaf_node.user_id()
                        == self.user_id =>
                {
                    return Ok(vec![])
                }
                Some(Proposal::Remove(leaf))
                    if leaf == group.own_leaf =>
                {
                    return Ok(vec![])
                }
                _ => {}
            }
        }
        let created = group.create_commit(&references)?;
        let mut message = vec![28u8];
        message.extend_from_slice(&created.commit_message);
        if let Some(welcome) = &created.welcome {
            message.extend_from_slice(welcome);
        }
        self.pending_commit = Some(PendingCommit {
            commit_message: created.commit_message,
            pending_group: created.pending_group,
            references,
        });
        Ok(vec![DaveAction::Binary(message)])
    }

    // 💡 ready_for_transition（op 23）を組み立てる
    fn ready_action(transition_id: u16) -> DaveAction {
        DaveAction::Json(json!({
            "op": 23,
            "d": { "transition_id": transition_id },
        }))
    }

    // 💡 invalid_commit_welcome（op 31）とリセット
    fn invalid_and_reset(
        &mut self,
        transition_id: u16,
    ) -> Result<Vec<DaveAction>, String> {
        let mut actions = vec![DaveAction::Json(json!({
            "op": 31,
            "d": { "transition_id": transition_id },
        }))];
        actions.extend(self.reset_and_rejoin()?);
        Ok(actions)
    }

    // 💡 JSONメッセージを処理する
    pub(crate) fn handle_json(
        &mut self,
        value: &Value,
    ) -> Result<Vec<DaveAction>, String> {
        self.handle_json_at(value, now_ms())
    }

    // 💡 JSONメッセージを処理する（時刻指定はテスト用）
    pub(crate) fn handle_json_at(
        &mut self,
        value: &Value,
        now_ms: u64,
    ) -> Result<Vec<DaveAction>, String> {
        let op = value_u64(value.get("op")).ok_or_else(|| {
            "音声ゲートウェイJSONにopがありません。".to_string()
        })?;
        let data = value.get("d").cloned().unwrap_or(Value::Null);
        match op {
            4 => {
                let version =
                    value_u64(data.get("dave_protocol_version"));
                match version {
                    Some(DAVE_PROTOCOL_VERSION) => {
                        self.protocol_version = version;
                        Ok(vec![])
                    }
                    Some(other) => Err(format!(
                        "DAVEプロトコル版 {} には対応していません（1のみ）。",
                        other
                    )),
                    None => Err(
                        "session descriptionにdave_protocol_versionがありません。E2EE必須の通話では参加できません。"
                            .to_string(),
                    ),
                }
            }
            11 => {
                if let Some(user_ids) =
                    data.get("user_ids").and_then(Value::as_array)
                {
                    for user_id in user_ids {
                        if let Some(user_id) = value_u64(Some(user_id))
                        {
                            self.expected_members.insert(user_id);
                        }
                    }
                }
                Ok(vec![])
            }
            13 => {
                if let Some(user_id) =
                    value_u64(data.get("user_id"))
                {
                    self.expected_members.remove(&user_id);
                }
                Ok(vec![])
            }
            21 => {
                let version =
                    value_u64(data.get("protocol_version"));
                if version != Some(DAVE_PROTOCOL_VERSION) {
                    return Err(format!(
                        "DAVEプロトコル版 {:?} には対応していません（1のみ）。",
                        version
                    ));
                }
                let transition_id =
                    value_u64(data.get("transition_id"))
                        .ok_or_else(|| {
                            "prepare_transitionにtransition_idがありません。"
                                .to_string()
                        })? as u16;
                if transition_id == 0 {
                    self.reset_and_rejoin()
                } else {
                    self.prepared_transition_id = Some(transition_id);
                    Ok(vec![])
                }
            }
            22 => {
                let transition_id =
                    value_u64(data.get("transition_id"))
                        .ok_or_else(|| {
                            "execute_transitionにtransition_idがありません。"
                                .to_string()
                        })? as u16;
                self.execute_transition_at(transition_id, now_ms)
            }
            24 => {
                let version =
                    value_u64(data.get("protocol_version"));
                if version != Some(DAVE_PROTOCOL_VERSION) {
                    return Err(format!(
                        "DAVEプロトコル版 {:?} には対応していません（1のみ）。",
                        version
                    ));
                }
                let epoch = value_u64(data.get("epoch"));
                if epoch == Some(1) {
                    self.reset_and_rejoin()
                } else {
                    Err(format!(
                        "prepare_epochのepoch {:?} には対応していません（1のみ）。",
                        epoch
                    ))
                }
            }
            other => Err(format!(
                "音声ゲートウェイJSON op {} はDAVEセッションでは扱えません。",
                other
            )),
        }
    }

    // 💡 transitionを実行して新epochへ切り替える
    pub(crate) fn execute_transition_at(
        &mut self,
        transition_id: u16,
        now_ms: u64,
    ) -> Result<Vec<DaveAction>, String> {
        if transition_id == 0 {
            return self.reset_and_rejoin();
        }
        let pending = match self.pending_transition.take() {
            Some(pending) if pending.transition_id == transition_id => {
                pending
            }
            Some(pending) => {
                let expected = pending.transition_id;
                self.pending_transition = Some(pending);
                return Err(format!(
                    "execute_transitionのtransition_id {} がpending {} と一致しません。",
                    transition_id, expected
                ));
            }
            None => {
                return Err(format!(
                    "transition_id {} のpending transitionがありません。",
                    transition_id
                ))
            }
        };
        // 💡 旧epochの受信鍵を最大10秒保持する
        if !self.decryptors.is_empty() {
            let old = std::mem::take(&mut self.decryptors);
            self.old_decryptors.push(OldEpochDecryptors {
                expires_at_ms: now_ms + OLD_EPOCH_RETENTION_MS,
                decryptors: old,
            });
        }
        self.prepared_transition_id = None;
        if pending.own_removed {
            self.group = None;
            self.encryptor = None;
            self.pending_key_package = None;
            self.pending_commit = None;
            // 💡 再参加用に単独グループとKeyPackageを作る
            return self.create_solo_and_key_package();
        }
        self.group = pending.group;
        self.rebuild_ratchets()?;
        // 💡 残った提案があれば次のcommitを作る
        self.maybe_create_commit()
    }

    // 💡 バイナリメッセージを処理する（seq・op付き）
    pub(crate) fn handle_binary(
        &mut self,
        bytes: &[u8],
    ) -> Result<Vec<DaveAction>, String> {
        if bytes.len() < 3 {
            return Err(
                "音声ゲートウェイのバイナリメッセージが短すぎます。"
                    .to_string(),
            );
        }
        let op = bytes[2];
        let payload = &bytes[3..];
        match op {
            25 => self.handle_external_sender(payload),
            27 => self.handle_proposals(payload),
            29 => self.handle_announce_commit(payload),
            30 => self.handle_welcome(payload),
            other => Err(format!(
                "音声ゲートウェイのバイナリop {} はDAVEセッションでは扱えません。",
                other
            )),
        }
    }

    // 💡 op 25: external sender package
    fn handle_external_sender(
        &mut self,
        payload: &[u8],
    ) -> Result<Vec<DaveAction>, String> {
        let mut reader = Reader::new(payload);
        let sender = ExternalSender::read(&mut reader)?;
        reader.ensure_done("external sender package")?;
        match &self.external_sender {
            Some(existing) if *existing == sender => {
                if self.group.is_none() {
                    self.create_solo_and_key_package()
                } else {
                    Ok(vec![])
                }
            }
            Some(_) => {
                self.external_sender = Some(sender);
                self.reset_and_rejoin()
            }
            None => {
                self.external_sender = Some(sender);
                self.create_solo_and_key_package()
            }
        }
    }

    // 💡 op 27: proposals（append・revoke）
    fn handle_proposals(
        &mut self,
        payload: &[u8],
    ) -> Result<Vec<DaveAction>, String> {
        let operation_type = *payload.first().ok_or_else(|| {
            "proposalsメッセージが空です。".to_string()
        })?;
        let rest = &payload[1..];
        match operation_type {
            0 => {
                let mut offset = 0usize;
                while offset < rest.len() {
                    let (authenticated, consumed) =
                        AuthenticatedContent::decode_mls_message_prefix(
                            &rest[offset..],
                        )?;
                    let message = &rest[offset..offset + consumed];
                    offset += consumed;
                    let proposal =
                        match &authenticated.content.content {
                            super::mls::Content::Proposal(
                                proposal,
                            ) => proposal.clone(),
                            _ => {
                                return Err(
                                    "proposalsメッセージにCommitが入っています。"
                                        .to_string(),
                                )
                            }
                        };
                    if let Proposal::Add(key_package) = &proposal {
                        let joining_id =
                            key_package.leaf_node.user_id();
                        if joining_id == self.user_id {
                            // 💡 自分へのAddはWelcome待ちのため無視する
                            continue;
                        }
                        if !self.expected_members.contains(&joining_id)
                        {
                            return Err(format!(
                                "予期していないユーザー {} のAdd提案を拒否しました。",
                                joining_id
                            ));
                        }
                        if self.members().contains(&joining_id) {
                            return Err(format!(
                                "既にグループ内にいるユーザー {} のAdd提案を拒否しました（重複credential）。",
                                joining_id
                            ));
                        }
                    }
                    let group = self.group.as_mut().ok_or_else(|| {
                        "MLSグループがないため提案を受け付けられません。"
                            .to_string()
                    })?;
                    group.cache_external_proposal(message)?;
                }
                self.maybe_create_commit()
            }
            1 => {
                // 💡 ProposalRef列の形式は32バイト固定列として扱う（要確認）
                if rest.len() % 32 != 0 {
                    return Err(
                        "revokeするProposalRef列の長さが不正です。"
                            .to_string(),
                    );
                }
                let mut revoked = Vec::new();
                for chunk in rest.chunks(32) {
                    revoked.push(chunk.to_vec());
                    if let Some(group) = &mut self.group {
                        group.revoke_proposal(chunk);
                    }
                }
                if let Some(pending) = &self.pending_commit {
                    if pending
                        .references
                        .iter()
                        .any(|reference| revoked.contains(reference))
                    {
                        self.pending_commit = None;
                    }
                }
                self.maybe_create_commit()
            }
            other => Err(format!(
                "proposalsのoperation_type {} は扱えません。",
                other
            )),
        }
    }

    // 💡 op 29: announce commit transition
    fn handle_announce_commit(
        &mut self,
        payload: &[u8],
    ) -> Result<Vec<DaveAction>, String> {
        if payload.len() < 2 {
            return Err(
                "announce commitメッセージが短すぎます。".to_string(),
            );
        }
        let transition_id =
            u16::from_be_bytes([payload[0], payload[1]]);
        let commit_message = &payload[2..];
        if let Some(prepared) = self.prepared_transition_id {
            if prepared != transition_id {
                return Err(format!(
                    "announce commitのtransition_id {} がprepare済み {} と一致しません。",
                    transition_id, prepared
                ));
            }
        }
        // 💡 自分のcommitが勝った場合
        if let Some(pending) = self.pending_commit.take() {
            if pending.commit_message == commit_message {
                self.pending_transition = Some(PendingTransition {
                    transition_id,
                    group: Some(pending.pending_group),
                    own_removed: false,
                });
                return Ok(vec![Self::ready_action(transition_id)]);
            }
            // 💡 別commitが勝ったためpendingは破棄して下で処理する
        }
        let mut next_group = match &self.group {
            Some(group) => group.clone(),
            None => return self.invalid_and_reset(transition_id),
        };
        match next_group.process_commit(commit_message) {
            Ok(outcome) => {
                self.pending_transition = Some(PendingTransition {
                    transition_id,
                    group: if outcome.own_removed {
                        None
                    } else {
                        Some(next_group)
                    },
                    own_removed: outcome.own_removed,
                });
                Ok(vec![Self::ready_action(transition_id)])
            }
            Err(_) => self.invalid_and_reset(transition_id),
        }
    }

    // 💡 op 30: welcome
    fn handle_welcome(
        &mut self,
        payload: &[u8],
    ) -> Result<Vec<DaveAction>, String> {
        if payload.len() < 2 {
            return Err("welcomeメッセージが短すぎます。".to_string());
        }
        let transition_id =
            u16::from_be_bytes([payload[0], payload[1]]);
        let welcome = &payload[2..];
        if let Some(prepared) = self.prepared_transition_id {
            if prepared != transition_id {
                return Err(format!(
                    "welcomeのtransition_id {} がprepare済み {} と一致しません。",
                    transition_id, prepared
                ));
            }
        }
        let pending = match self.pending_key_package.take() {
            Some(pending) => pending,
            None => return self.invalid_and_reset(transition_id),
        };
        let external_sender = match &self.external_sender {
            Some(sender) => sender.clone(),
            None => return self.invalid_and_reset(transition_id),
        };
        match MlsGroup::process_welcome(
            &self.group_id,
            self.user_id,
            self.signature_secret.clone(),
            external_sender,
            &pending.key_package,
            &pending.init_secret,
            &pending.leaf_secret,
            welcome,
        ) {
            Ok(group) => {
                self.pending_transition = Some(PendingTransition {
                    transition_id,
                    group: Some(group),
                    own_removed: false,
                });
                Ok(vec![Self::ready_action(transition_id)])
            }
            Err(_) => self.invalid_and_reset(transition_id),
        }
    }

    // 💡 フレームを暗号化する
    pub(crate) fn encrypt_frame(
        &mut self,
        codec: FrameCodec,
        frame: &[u8],
    ) -> Result<Vec<u8>, String> {
        if codec == FrameCodec::Opus && frame == SILENCE_PACKET {
            return Ok(frame.to_vec());
        }
        let encryptor = self.encryptor.as_mut().ok_or_else(|| {
            "DAVEセッションが確立していないためフレームを暗号化できません。"
                .to_string()
        })?;
        encryptor.encrypt(codec, frame)
    }

    // 💡 フレームを復号する
    pub(crate) fn decrypt_frame(
        &mut self,
        sender_user_id: u64,
        frame: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.decrypt_frame_at(sender_user_id, frame, now_ms())
    }

    // 💡 フレームを復号する（時刻指定はテスト用、旧epochは10秒まで）
    pub(crate) fn decrypt_frame_at(
        &mut self,
        sender_user_id: u64,
        frame: &[u8],
        now_ms: u64,
    ) -> Result<Vec<u8>, String> {
        if frame == SILENCE_PACKET {
            return Ok(frame.to_vec());
        }
        self.old_decryptors
            .retain(|old| now_ms <= old.expires_at_ms);
        let mut last_error = None;
        if let Some(decryptor) = self.decryptors.get_mut(&sender_user_id)
        {
            match decryptor.decrypt(frame) {
                Ok(plain) => return Ok(plain),
                Err(error) => last_error = Some(error),
            }
        }
        for old in self.old_decryptors.iter_mut().rev() {
            if let Some(decryptor) =
                old.decryptors.get_mut(&sender_user_id)
            {
                match decryptor.decrypt(frame) {
                    Ok(plain) => return Ok(plain),
                    Err(error) => last_error = Some(error),
                }
            }
        }
        Err(last_error.unwrap_or_else(|| {
            format!(
                "ユーザー {} のDAVE受信鍵がありません。",
                sender_user_id
            )
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::crypto::{p256_public_key, p256_random_secret};
    use super::super::mls::create_external_proposal_for_test;
    use super::*;

    // 💡 テスト用外部送信者
    fn external_sender() -> (Vec<u8>, ExternalSender, Vec<u8>) {
        let secret = p256_random_secret().unwrap();
        let sender = ExternalSender {
            signature_key: p256_public_key(&secret).unwrap(),
            identity: 0u64.to_be_bytes().to_vec(),
        };
        // 💡 op 25メッセージ（seq・op・ExternalSender）
        let mut payload = Vec::new();
        crate::dave::crypto::mls_write_vec(
            &mut payload,
            &sender.signature_key,
        );
        payload.extend_from_slice(&1u16.to_be_bytes());
        crate::dave::crypto::mls_write_vec(
            &mut payload,
            &sender.identity,
        );
        let mut message = vec![0u8, 1, 25];
        message.extend_from_slice(&payload);
        (secret, sender, message)
    }

    // 💡 テスト用セッション
    fn session(user_id: u64, channel_id: u64) -> DaveSession {
        DaveSession::new(
            user_id,
            channel_id,
            p256_random_secret().unwrap(),
        )
        .unwrap()
    }

    // 💡 アクションからバイナリを取り出す
    fn binary(actions: &[DaveAction]) -> Vec<u8> {
        match &actions[0] {
            DaveAction::Binary(bytes) => bytes.clone(),
            other => panic!("バイナリではありません: {:?}", other),
        }
    }

    // 💡 op 27 appendメッセージを組み立てる
    fn proposals_message(proposal: &[u8]) -> Vec<u8> {
        let mut message = vec![0u8, 2, 27, 0];
        message.extend_from_slice(proposal);
        message
    }

    // 💡 op 29メッセージを組み立てる
    fn announce_message(
        transition_id: u16,
        commit_message: &[u8],
    ) -> Vec<u8> {
        let mut message = vec![0u8, 3, 29];
        message.extend_from_slice(&transition_id.to_be_bytes());
        message.extend_from_slice(commit_message);
        message
    }

    // 💡 op 30メッセージを組み立てる
    fn welcome_message(
        transition_id: u16,
        welcome: &[u8],
    ) -> Vec<u8> {
        let mut message = vec![0u8, 4, 30];
        message.extend_from_slice(&transition_id.to_be_bytes());
        message.extend_from_slice(welcome);
        message
    }

    // 💡 execute_transition JSON
    fn execute(transition_id: u16) -> Value {
        json!({
            "op": 22,
            "d": { "transition_id": transition_id },
        })
    }

    // 💡 clients_connect JSON
    fn clients_connect(user_ids: &[u64]) -> Value {
        json!({
            "op": 11,
            "d": {
                "user_ids": user_ids
                    .iter()
                    .map(|user_id| user_id.to_string())
                    .collect::<Vec<_>>(),
            },
        })
    }

    // 🧪 モックゲートウェイで参加・追加・削除まで通す
    #[test]
    fn mock_gateway_flow() {
        let channel_id = 555000111u64;
        let group_id = channel_id.to_be_bytes().to_vec();
        let (external_secret, _external, external_message) =
            external_sender();
        let mut alice = session(1001, channel_id);
        let mut bob = session(1002, channel_id);
        let mut carol = session(1003, channel_id);
        for session in [&mut alice, &mut bob, &mut carol] {
            session
                .handle_json(&json!({
                    "op": 4,
                    "d": { "dave_protocol_version": 1 },
                }))
                .unwrap();
        }
        alice
            .handle_json(&clients_connect(&[1002, 1003]))
            .unwrap();
        bob.handle_json(&clients_connect(&[1001, 1003]))
            .unwrap();
        carol
            .handle_json(&clients_connect(&[1001, 1002]))
            .unwrap();

        // 💡 op 25で単独グループとKeyPackage（op 26）が出る
        let alice_kp = binary(
            &alice.handle_binary(&external_message).unwrap(),
        );
        assert_eq!(alice_kp[0], 26);
        let bob_kp =
            binary(&bob.handle_binary(&external_message).unwrap());
        let bob_package = parse_key_package_message(&bob_kp).unwrap();
        assert_eq!(alice.epoch(), Some(0));

        // 💡 ゲートウェイがBobのAdd提案（op 27）をAliceへ配る
        let proposal = create_external_proposal_for_test(
            &group_id,
            0,
            Proposal::Add(bob_package),
            &external_secret,
        )
        .unwrap();
        let actions = alice
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        let commit_welcome = binary(&actions);
        assert_eq!(commit_welcome[0], 28);
        let (commit_message, welcome) =
            parse_commit_welcome(&commit_welcome).unwrap();
        let welcome = welcome.unwrap();

        // 💡 BobはWelcome（op 30）、Aliceはannounce（op 29）でready
        let actions = bob
            .handle_binary(&welcome_message(1, &welcome))
            .unwrap();
        assert_eq!(
            actions,
            vec![DaveAction::Json(json!({
                "op": 23,
                "d": { "transition_id": 1 },
            }))]
        );
        alice
            .handle_binary(&announce_message(1, &commit_message))
            .unwrap();
        alice.handle_json_at(&execute(1), 1_000).unwrap();
        bob.handle_json_at(&execute(1), 1_000).unwrap();
        assert_eq!(alice.epoch(), Some(1));
        assert_eq!(bob.epoch(), Some(1));
        assert_eq!(alice.members(), vec![1001, 1002]);
        assert_eq!(
            alice.epoch_authenticator_code().unwrap().unwrap(),
            bob.epoch_authenticator_code().unwrap().unwrap()
        );

        // 💡 フレーム暗号化の往復
        let encrypted = alice
            .encrypt_frame(FrameCodec::Opus, b"hello from alice")
            .unwrap();
        assert_eq!(
            bob.decrypt_frame_at(1001, &encrypted, 1_100)
                .unwrap(),
            b"hello from alice"
        );
        let encrypted = bob
            .encrypt_frame(FrameCodec::Opus, b"hello from bob")
            .unwrap();
        assert_eq!(
            alice
                .decrypt_frame_at(1002, &encrypted, 1_100)
                .unwrap(),
            b"hello from bob"
        );

        // 💡 Carolを追加する（AliceとBobが競合し、Aliceが勝つ）
        let carol_kp =
            binary(&carol.handle_binary(&external_message).unwrap());
        let carol_package =
            parse_key_package_message(&carol_kp).unwrap();
        let proposal = create_external_proposal_for_test(
            &group_id,
            1,
            Proposal::Add(carol_package),
            &external_secret,
        )
        .unwrap();
        let alice_actions = alice
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        let _bob_actions = bob
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        let (commit_message, welcome) =
            parse_commit_welcome(&binary(&alice_actions)).unwrap();
        let welcome = welcome.unwrap();
        alice
            .handle_binary(&announce_message(2, &commit_message))
            .unwrap();
        bob.handle_binary(&announce_message(2, &commit_message))
            .unwrap();
        carol
            .handle_binary(&welcome_message(2, &welcome))
            .unwrap();
        for session in [&mut alice, &mut bob, &mut carol] {
            session.handle_json_at(&execute(2), 2_000).unwrap();
            assert_eq!(session.epoch(), Some(2));
            assert_eq!(session.members().len(), 3);
        }
        let encrypted = carol
            .encrypt_frame(FrameCodec::Opus, b"hello from carol")
            .unwrap();
        assert_eq!(
            alice
                .decrypt_frame_at(1003, &encrypted, 2_100)
                .unwrap(),
            b"hello from carol"
        );
        // 💡 削除後に旧epoch鍵で読むためのフレームを残す
        let old_frame_1 = carol
            .encrypt_frame(FrameCodec::Opus, b"old epoch one")
            .unwrap();
        let old_frame_2 = carol
            .encrypt_frame(FrameCodec::Opus, b"old epoch two")
            .unwrap();

        // 💡 CarolをRemoveする
        let carol_leaf = alice
            .group
            .as_ref()
            .unwrap()
            .members()
            .into_iter()
            .find(|(_, user_id)| *user_id == 1003)
            .unwrap()
            .0;
        let proposal = create_external_proposal_for_test(
            &group_id,
            2,
            Proposal::Remove(carol_leaf),
            &external_secret,
        )
        .unwrap();
        let alice_actions = alice
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        let _bob_actions = bob
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        let carol_actions = carol
            .handle_binary(&proposals_message(&proposal))
            .unwrap();
        // 💡 自分へのRemoveではcommitを作らない
        assert!(carol_actions.is_empty());
        let (commit_message, welcome) =
            parse_commit_welcome(&binary(&alice_actions)).unwrap();
        assert!(welcome.is_none());
        alice
            .handle_binary(&announce_message(3, &commit_message))
            .unwrap();
        bob.handle_binary(&announce_message(3, &commit_message))
            .unwrap();
        carol
            .handle_binary(&announce_message(3, &commit_message))
            .unwrap();
        alice.handle_json_at(&execute(3), 3_000).unwrap();
        bob.handle_json_at(&execute(3), 3_000).unwrap();
        let carol_actions =
            carol.handle_json_at(&execute(3), 3_000).unwrap();
        assert_eq!(alice.epoch(), Some(3));
        assert_eq!(alice.members(), vec![1001, 1002]);
        // 💡 Carolは単独グループへ戻り再参加用KeyPackageを出す
        assert_eq!(carol.epoch(), Some(0));
        assert_eq!(binary(&carol_actions)[0], 26);

        // 💡 旧epochのフレームは10秒以内だけ読める
        assert_eq!(
            alice
                .decrypt_frame_at(1003, &old_frame_1, 5_000)
                .unwrap(),
            b"old epoch one"
        );
        assert!(alice
            .decrypt_frame_at(1003, &old_frame_2, 20_000)
            .is_err());
    }

    // 🧪 不正Welcomeではop 31とリセット・新KeyPackageを返す
    #[test]
    fn invalid_welcome_resets() {
        let channel_id = 555000222u64;
        let (_secret, _external, external_message) =
            external_sender();
        let mut dave = session(1004, channel_id);
        dave.handle_binary(&external_message).unwrap();
        let actions = dave
            .handle_binary(&welcome_message(7, b"not a welcome"))
            .unwrap();
        assert_eq!(
            actions[0],
            DaveAction::Json(json!({
                "op": 31,
                "d": { "transition_id": 7 },
            }))
        );
        assert_eq!(binary(&actions[1..])[0], 26);
        assert_eq!(dave.epoch(), Some(0));
    }

    // 🧪 prepare_epochとtransition 0でリセットする
    #[test]
    fn prepare_epoch_and_transition_zero_reset() {
        let channel_id = 555000333u64;
        let (_secret, _external, external_message) =
            external_sender();
        let mut erin = session(1005, channel_id);
        erin.handle_binary(&external_message).unwrap();
        let actions = erin
            .handle_json(&json!({
                "op": 24,
                "d": { "protocol_version": 1, "epoch": 1 },
            }))
            .unwrap();
        assert_eq!(binary(&actions)[0], 26);
        assert_eq!(erin.epoch(), Some(0));
        let actions = erin
            .handle_json(&json!({
                "op": 21,
                "d": { "protocol_version": 1, "transition_id": 0 },
            }))
            .unwrap();
        assert_eq!(binary(&actions)[0], 26);
        // 💡 対応外プロトコル版は明示エラー
        assert!(erin
            .handle_json(&json!({
                "op": 21,
                "d": { "protocol_version": 2, "transition_id": 1 },
            }))
            .is_err());
        assert!(erin
            .handle_json(&json!({
                "op": 4,
                "d": { "dave_protocol_version": 0 },
            }))
            .is_err());
    }
}
