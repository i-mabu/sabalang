// 📌 MLS（RFC 9420）DAVE向けサブセット
// 💡 ciphersuite 2（DHKEMP256_AES128GCM_SHA256_P256）・
// 💡 basic credential・external_senders拡張・Add/Remove提案・
// 💡 PublicMessageのみを扱う。対象外は明示エラーにする

use super::crypto::*;
use std::collections::HashMap;

// 📌 定数
pub(crate) const MLS_VERSION: u16 = 1;
pub(crate) const MLS_CIPHER_SUITE: u16 = 2;
const WIRE_PUBLIC: u16 = 1;
const WIRE_WELCOME: u16 = 3;
const WIRE_KEY_PACKAGE: u16 = 5;
const EXT_EXTERNAL_SENDERS: u16 = 0x0005;
const EXT_RATCHET_TREE: u16 = 0x0002;
const PROPOSAL_ADD: u16 = 1;
const PROPOSAL_REMOVE: u16 = 3;

// 📌 読み取りカーソル
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    // 💡 新規カーソル
    pub(crate) fn new(data: &'a [u8]) -> Reader<'a> {
        Reader { data, pos: 0 }
    }

    // 💡 残りバイト数
    pub(crate) fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    // 💡 終端確認
    pub(crate) fn ensure_done(&self, what: &str) -> Result<(), String> {
        if self.remaining() != 0 {
            return Err(format!(
                "{}の末尾に余分なバイトがあります。",
                what
            ));
        }
        Ok(())
    }

    // 💡 固定長読み取り
    pub(crate) fn take(&mut self, len: usize) -> Result<&'a [u8], String> {
        if self.remaining() < len {
            return Err("MLSメッセージが途中で終わっています。"
                .to_string());
        }
        let out = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(out)
    }

    // 💡 uint8
    pub(crate) fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    // 💡 uint16（ビッグエンディアン）
    pub(crate) fn u16(&mut self) -> Result<u16, String> {
        let bytes = self.take(2)?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]))
    }

    // 💡 uint32
    pub(crate) fn u32(&mut self) -> Result<u32, String> {
        let bytes = self.take(4)?;
        Ok(u32::from_be_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3],
        ]))
    }

    // 💡 uint64
    pub(crate) fn u64(&mut self) -> Result<u64, String> {
        let bytes = self.take(8)?;
        let mut buf = [0u8; 8];
        buf.copy_from_slice(bytes);
        Ok(u64::from_be_bytes(buf))
    }

    // 💡 MLS varint（RFC 9420 §2.1.2）
    pub(crate) fn varint(&mut self) -> Result<usize, String> {
        let first = self.u8()?;
        match first >> 6 {
            0 => Ok((first & 0x3f) as usize),
            1 => {
                let second = self.u8()?;
                Ok((((first & 0x3f) as usize) << 8) | second as usize)
            }
            2 => {
                let rest = self.take(3)?;
                Ok((((first & 0x3f) as usize) << 24)
                    | ((rest[0] as usize) << 16)
                    | ((rest[1] as usize) << 8)
                    | rest[2] as usize)
            }
            _ => {
                let rest = self.take(7)?;
                let mut value = (first & 0x3f) as u64;
                for byte in rest {
                    value = (value << 8) | *byte as u64;
                }
                usize::try_from(value).map_err(|_| {
                    "MLS varintが大きすぎます。".to_string()
                })
            }
        }
    }

    // 💡 <V>バイト列
    pub(crate) fn vec_bytes(&mut self) -> Result<Vec<u8>, String> {
        let len = self.varint()?;
        Ok(self.take(len)?.to_vec())
    }

    // 💡 <V>の内側を読むためのサブカーソル
    pub(crate) fn vec_reader(&mut self) -> Result<Reader<'a>, String> {
        let len = self.varint()?;
        Ok(Reader::new(self.take(len)?))
    }
}

// 💡 uint16列を<V>で書く
fn write_u16_vec(out: &mut Vec<u8>, values: &[u16]) {
    let mut body = Vec::new();
    for value in values {
        body.extend_from_slice(&value.to_be_bytes());
    }
    mls_write_vec(out, &body);
}

// 💡 uint16列の<V>を読む
fn read_u16_vec(reader: &mut Reader) -> Result<Vec<u16>, String> {
    let mut sub = reader.vec_reader()?;
    let mut out = Vec::new();
    while sub.remaining() > 0 {
        out.push(sub.u16()?);
    }
    Ok(out)
}

// 📌 拡張
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Extension {
    pub(crate) extension_type: u16,
    pub(crate) data: Vec<u8>,
}

// 💡 拡張列を書く
fn write_extensions(out: &mut Vec<u8>, extensions: &[Extension]) {
    let mut body = Vec::new();
    for extension in extensions {
        body.extend_from_slice(
            &extension.extension_type.to_be_bytes(),
        );
        mls_write_vec(&mut body, &extension.data);
    }
    mls_write_vec(out, &body);
}

// 💡 拡張列を読む
fn read_extensions(reader: &mut Reader) -> Result<Vec<Extension>, String> {
    let mut sub = reader.vec_reader()?;
    let mut out = Vec::new();
    while sub.remaining() > 0 {
        let extension_type = sub.u16()?;
        let data = sub.vec_bytes()?;
        out.push(Extension {
            extension_type,
            data,
        });
    }
    Ok(out)
}

// 💡 credential（basicのみ）を書く
fn write_credential(out: &mut Vec<u8>, identity: &[u8]) {
    out.extend_from_slice(&1u16.to_be_bytes());
    mls_write_vec(out, identity);
}

// 💡 credential（basicのみ）を読む
fn read_credential(reader: &mut Reader) -> Result<Vec<u8>, String> {
    let credential_type = reader.u16()?;
    if credential_type != 1 {
        return Err(format!(
            "MLS credential type {} はDAVEでは使えません（basicのみ）。",
            credential_type
        ));
    }
    reader.vec_bytes()
}

// 📌 Capabilities
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Capabilities {
    pub(crate) versions: Vec<u16>,
    pub(crate) cipher_suites: Vec<u16>,
    pub(crate) extensions: Vec<u16>,
    pub(crate) proposals: Vec<u16>,
    pub(crate) credentials: Vec<u16>,
}

impl Capabilities {
    // 💡 DAVE向けの既定値
    pub(crate) fn dave_default() -> Capabilities {
        Capabilities {
            versions: vec![MLS_VERSION],
            cipher_suites: vec![MLS_CIPHER_SUITE],
            extensions: vec![],
            proposals: vec![],
            credentials: vec![1],
        }
    }

    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        write_u16_vec(out, &self.versions);
        write_u16_vec(out, &self.cipher_suites);
        write_u16_vec(out, &self.extensions);
        write_u16_vec(out, &self.proposals);
        write_u16_vec(out, &self.credentials);
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<Capabilities, String> {
        Ok(Capabilities {
            versions: read_u16_vec(reader)?,
            cipher_suites: read_u16_vec(reader)?,
            extensions: read_u16_vec(reader)?,
            proposals: read_u16_vec(reader)?,
            credentials: read_u16_vec(reader)?,
        })
    }

    // 💡 DAVEで使えるか確認する
    fn validate_dave(&self) -> Result<(), String> {
        if !self.versions.contains(&MLS_VERSION)
            || !self.cipher_suites.contains(&MLS_CIPHER_SUITE)
            || !self.credentials.contains(&1)
        {
            return Err(
                "LeafNodeのcapabilitiesがDAVE（MLS 1.0・ciphersuite 2・basic credential）に対応していません。"
                    .to_string(),
            );
        }
        Ok(())
    }
}

// 📌 LeafNode
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeafNode {
    pub(crate) encryption_key: Vec<u8>,
    pub(crate) signature_key: Vec<u8>,
    pub(crate) identity: Vec<u8>,
    pub(crate) capabilities: Capabilities,
    // 💡 1=key_package、2=update、3=commit
    pub(crate) source: u8,
    pub(crate) lifetime: Option<(u64, u64)>,
    pub(crate) parent_hash: Option<Vec<u8>>,
    pub(crate) extensions: Vec<Extension>,
    pub(crate) signature: Vec<u8>,
}

impl LeafNode {
    // 💡 署名対象（LeafNodeTBS）を書く
    fn write_tbs(
        &self,
        out: &mut Vec<u8>,
        group_context: Option<(&[u8], u32)>,
    ) {
        mls_write_vec(out, &self.encryption_key);
        mls_write_vec(out, &self.signature_key);
        write_credential(out, &self.identity);
        self.capabilities.write(out);
        out.push(self.source);
        match self.source {
            1 => {
                let (not_before, not_after) =
                    self.lifetime.unwrap_or((0, u64::MAX));
                out.extend_from_slice(&not_before.to_be_bytes());
                out.extend_from_slice(&not_after.to_be_bytes());
            }
            3 => {
                mls_write_vec(
                    out,
                    self.parent_hash.as_deref().unwrap_or(&[]),
                );
            }
            _ => {}
        }
        write_extensions(out, &self.extensions);
        if self.source != 1 {
            if let Some((group_id, leaf_index)) = group_context {
                mls_write_vec(out, group_id);
                out.extend_from_slice(&leaf_index.to_be_bytes());
            }
        }
    }

    // 💡 全体を書く
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.write_tbs(out, None);
        mls_write_vec(out, &self.signature);
    }

    // 💡 符号化する
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out
    }

    // 💡 読む
    pub(crate) fn read(reader: &mut Reader) -> Result<LeafNode, String> {
        let encryption_key = reader.vec_bytes()?;
        let signature_key = reader.vec_bytes()?;
        let identity = read_credential(reader)?;
        let capabilities = Capabilities::read(reader)?;
        let source = reader.u8()?;
        let (lifetime, parent_hash) = match source {
            1 => {
                let not_before = reader.u64()?;
                let not_after = reader.u64()?;
                (Some((not_before, not_after)), None)
            }
            2 => (None, None),
            3 => (None, Some(reader.vec_bytes()?)),
            other => {
                return Err(format!(
                    "LeafNode source {} は使えません。",
                    other
                ))
            }
        };
        let extensions = read_extensions(reader)?;
        let signature = reader.vec_bytes()?;
        Ok(LeafNode {
            encryption_key,
            signature_key,
            identity,
            capabilities,
            source,
            lifetime,
            parent_hash,
            extensions,
            signature,
        })
    }

    // 💡 署名する
    pub(crate) fn sign(
        &mut self,
        signature_secret: &[u8],
        group_context: Option<(&[u8], u32)>,
    ) -> Result<(), String> {
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs, group_context);
        self.signature =
            sign_with_label(signature_secret, "LeafNodeTBS", &tbs)?;
        Ok(())
    }

    // 💡 DAVE向け妥当性と署名を検証する
    pub(crate) fn validate(
        &self,
        group_context: Option<(&[u8], u32)>,
    ) -> Result<(), String> {
        p256_validate_public_key(&self.encryption_key)?;
        p256_validate_public_key(&self.signature_key)?;
        if self.identity.len() != 8 {
            return Err(
                "LeafNodeのidentityはユーザーIDの8バイト（ビッグエンディアン）にしてください。"
                    .to_string(),
            );
        }
        self.capabilities.validate_dave()?;
        if !self.extensions.is_empty() {
            return Err(
                "LeafNode拡張はDAVEでは使えません。".to_string(),
            );
        }
        if self.source == 1 {
            if self.lifetime != Some((0, u64::MAX)) {
                return Err(
                    "KeyPackageのlifetimeは not_before=0・not_after=2^64-1 にしてください。"
                        .to_string(),
                );
            }
        }
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs, group_context);
        verify_with_label(
            &self.signature_key,
            "LeafNodeTBS",
            &tbs,
            &self.signature,
        )
    }

    // 💡 ユーザーID
    pub(crate) fn user_id(&self) -> u64 {
        let mut buf = [0u8; 8];
        if self.identity.len() == 8 {
            buf.copy_from_slice(&self.identity);
        }
        u64::from_be_bytes(buf)
    }
}

// 📌 ParentNode
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ParentNode {
    pub(crate) encryption_key: Vec<u8>,
    pub(crate) parent_hash: Vec<u8>,
    pub(crate) unmerged_leaves: Vec<u32>,
}

impl ParentNode {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        mls_write_vec(out, &self.encryption_key);
        mls_write_vec(out, &self.parent_hash);
        let mut body = Vec::new();
        for leaf in &self.unmerged_leaves {
            body.extend_from_slice(&leaf.to_be_bytes());
        }
        mls_write_vec(out, &body);
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<ParentNode, String> {
        let encryption_key = reader.vec_bytes()?;
        let parent_hash = reader.vec_bytes()?;
        let mut sub = reader.vec_reader()?;
        let mut unmerged_leaves = Vec::new();
        while sub.remaining() > 0 {
            unmerged_leaves.push(sub.u32()?);
        }
        Ok(ParentNode {
            encryption_key,
            parent_hash,
            unmerged_leaves,
        })
    }
}

// 📌 ラチェット木のノード
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    Leaf(LeafNode),
    Parent(ParentNode),
}

impl Node {
    // 💡 暗号化公開鍵
    fn encryption_key(&self) -> &[u8] {
        match self {
            Node::Leaf(leaf) => &leaf.encryption_key,
            Node::Parent(parent) => &parent.encryption_key,
        }
    }

    // 💡 Nodeとして書く（type + 本体）
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Node::Leaf(leaf) => {
                out.push(1);
                leaf.write(out);
            }
            Node::Parent(parent) => {
                out.push(2);
                parent.write(out);
            }
        }
    }

    // 💡 Nodeとして読む
    fn read(reader: &mut Reader) -> Result<Node, String> {
        match reader.u8()? {
            1 => Ok(Node::Leaf(LeafNode::read(reader)?)),
            2 => Ok(Node::Parent(ParentNode::read(reader)?)),
            other => Err(format!(
                "ラチェット木のノード種別 {} は使えません。",
                other
            )),
        }
    }
}

// 📌 KeyPackage
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyPackage {
    pub(crate) init_key: Vec<u8>,
    pub(crate) leaf_node: LeafNode,
    pub(crate) extensions: Vec<Extension>,
    pub(crate) signature: Vec<u8>,
}

impl KeyPackage {
    // 💡 署名対象を書く
    fn write_tbs(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&MLS_VERSION.to_be_bytes());
        out.extend_from_slice(&MLS_CIPHER_SUITE.to_be_bytes());
        mls_write_vec(out, &self.init_key);
        self.leaf_node.write(out);
        write_extensions(out, &self.extensions);
    }

    // 💡 全体を書く
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        self.write_tbs(out);
        mls_write_vec(out, &self.signature);
    }

    // 💡 符号化する
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out
    }

    // 💡 MLSMessageとして符号化する（op 26用）
    pub(crate) fn encode_mls_message(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&MLS_VERSION.to_be_bytes());
        out.extend_from_slice(&WIRE_KEY_PACKAGE.to_be_bytes());
        self.write(&mut out);
        out
    }

    // 💡 読む
    pub(crate) fn read(reader: &mut Reader) -> Result<KeyPackage, String> {
        let version = reader.u16()?;
        let cipher_suite = reader.u16()?;
        if version != MLS_VERSION || cipher_suite != MLS_CIPHER_SUITE {
            return Err(format!(
                "KeyPackageのMLS版{}・ciphersuite{}はDAVEでは使えません。",
                version, cipher_suite
            ));
        }
        let init_key = reader.vec_bytes()?;
        let leaf_node = LeafNode::read(reader)?;
        let extensions = read_extensions(reader)?;
        let signature = reader.vec_bytes()?;
        Ok(KeyPackage {
            init_key,
            leaf_node,
            extensions,
            signature,
        })
    }

    // 💡 署名する
    pub(crate) fn sign(
        &mut self,
        signature_secret: &[u8],
    ) -> Result<(), String> {
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs);
        self.signature =
            sign_with_label(signature_secret, "KeyPackageTBS", &tbs)?;
        Ok(())
    }

    // 💡 検証する
    pub(crate) fn validate(&self) -> Result<(), String> {
        p256_validate_public_key(&self.init_key)?;
        if self.init_key == self.leaf_node.encryption_key {
            return Err(
                "KeyPackageのinit_keyとleafのencryption_keyは別にしてください。"
                    .to_string(),
            );
        }
        if self.leaf_node.source != 1 {
            return Err(
                "KeyPackageのLeafNode sourceはkey_packageにしてください。"
                    .to_string(),
            );
        }
        if !self.extensions.is_empty() {
            return Err(
                "KeyPackage拡張はDAVEでは使えません。".to_string(),
            );
        }
        self.leaf_node.validate(None)?;
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs);
        verify_with_label(
            &self.leaf_node.signature_key,
            "KeyPackageTBS",
            &tbs,
            &self.signature,
        )
    }

    // 💡 KeyPackageRef
    pub(crate) fn reference(&self) -> Vec<u8> {
        ref_hash(
            "MLS 1.0 KeyPackage Reference",
            &self.encode(),
        )
        .to_vec()
    }
}

// 💡 KeyPackageを新規作成する（init鍵・leaf鍵も返す）
pub(crate) fn create_key_package(
    user_id: u64,
    signature_secret: &[u8],
) -> Result<(KeyPackage, Vec<u8>, Vec<u8>), String> {
    let (init_secret, init_key) = hpke_generate_key_pair()?;
    let (leaf_secret, leaf_key) = hpke_generate_key_pair()?;
    let mut leaf_node = LeafNode {
        encryption_key: leaf_key,
        signature_key: p256_public_key(signature_secret)?,
        identity: user_id.to_be_bytes().to_vec(),
        capabilities: Capabilities::dave_default(),
        source: 1,
        lifetime: Some((0, u64::MAX)),
        parent_hash: None,
        extensions: vec![],
        signature: vec![],
    };
    leaf_node.sign(signature_secret, None)?;
    let mut key_package = KeyPackage {
        init_key,
        leaf_node,
        extensions: vec![],
        signature: vec![],
    };
    key_package.sign(signature_secret)?;
    Ok((key_package, init_secret, leaf_secret))
}

// 📌 ExternalSender
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ExternalSender {
    pub(crate) signature_key: Vec<u8>,
    pub(crate) identity: Vec<u8>,
}

impl ExternalSender {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        mls_write_vec(out, &self.signature_key);
        write_credential(out, &self.identity);
    }

    // 💡 読む
    pub(crate) fn read(
        reader: &mut Reader,
    ) -> Result<ExternalSender, String> {
        let signature_key = reader.vec_bytes()?;
        let identity = read_credential(reader)?;
        p256_validate_public_key(&signature_key)?;
        Ok(ExternalSender {
            signature_key,
            identity,
        })
    }

    // 💡 external_senders拡張にする
    fn to_extension(&self) -> Extension {
        let mut body = Vec::new();
        self.write(&mut body);
        let mut data = Vec::new();
        mls_write_vec(&mut data, &body);
        Extension {
            extension_type: EXT_EXTERNAL_SENDERS,
            data,
        }
    }
}

// 📌 GroupContext
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupContext {
    pub(crate) group_id: Vec<u8>,
    pub(crate) epoch: u64,
    pub(crate) tree_hash: Vec<u8>,
    pub(crate) confirmed_transcript_hash: Vec<u8>,
    pub(crate) extensions: Vec<Extension>,
}

impl GroupContext {
    // 💡 書く
    pub(crate) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&MLS_VERSION.to_be_bytes());
        out.extend_from_slice(&MLS_CIPHER_SUITE.to_be_bytes());
        mls_write_vec(out, &self.group_id);
        out.extend_from_slice(&self.epoch.to_be_bytes());
        mls_write_vec(out, &self.tree_hash);
        mls_write_vec(out, &self.confirmed_transcript_hash);
        write_extensions(out, &self.extensions);
    }

    // 💡 符号化する
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write(&mut out);
        out
    }

    // 💡 読む
    pub(crate) fn read(
        reader: &mut Reader,
    ) -> Result<GroupContext, String> {
        let version = reader.u16()?;
        let cipher_suite = reader.u16()?;
        if version != MLS_VERSION || cipher_suite != MLS_CIPHER_SUITE {
            return Err(format!(
                "GroupContextのMLS版{}・ciphersuite{}はDAVEでは使えません。",
                version, cipher_suite
            ));
        }
        Ok(GroupContext {
            group_id: reader.vec_bytes()?,
            epoch: reader.u64()?,
            tree_hash: reader.vec_bytes()?,
            confirmed_transcript_hash: reader.vec_bytes()?,
            extensions: read_extensions(reader)?,
        })
    }

    // 💡 external_senders拡張を取り出す
    pub(crate) fn external_senders(
        &self,
    ) -> Result<Vec<ExternalSender>, String> {
        let mut found = Vec::new();
        for extension in &self.extensions {
            if extension.extension_type == EXT_EXTERNAL_SENDERS {
                let mut reader = Reader::new(&extension.data);
                let mut sub = reader.vec_reader()?;
                while sub.remaining() > 0 {
                    found.push(ExternalSender::read(&mut sub)?);
                }
                reader.ensure_done("external_senders拡張")?;
            } else {
                return Err(format!(
                    "GroupContext拡張 {} はDAVEでは使えません。",
                    extension.extension_type
                ));
            }
        }
        Ok(found)
    }
}

// 📌 提案（DAVEはAdd・Removeのみ）
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Proposal {
    Add(KeyPackage),
    Remove(u32),
}

impl Proposal {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Proposal::Add(key_package) => {
                out.extend_from_slice(&PROPOSAL_ADD.to_be_bytes());
                key_package.write(out);
            }
            Proposal::Remove(leaf_index) => {
                out.extend_from_slice(&PROPOSAL_REMOVE.to_be_bytes());
                out.extend_from_slice(&leaf_index.to_be_bytes());
            }
        }
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<Proposal, String> {
        match reader.u16()? {
            PROPOSAL_ADD => {
                Ok(Proposal::Add(KeyPackage::read(reader)?))
            }
            PROPOSAL_REMOVE => Ok(Proposal::Remove(reader.u32()?)),
            other => Err(format!(
                "MLS提案種別 {} はDAVEでは使えません（Add・Removeのみ）。",
                other
            )),
        }
    }
}

// 📌 UpdatePath
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UpdatePathNode {
    pub(crate) encryption_key: Vec<u8>,
    pub(crate) encrypted_path_secrets: Vec<(Vec<u8>, Vec<u8>)>,
}

// 💡 UpdatePath本体
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UpdatePath {
    pub(crate) leaf_node: LeafNode,
    pub(crate) nodes: Vec<UpdatePathNode>,
}

impl UpdatePath {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        self.leaf_node.write(out);
        let mut body = Vec::new();
        for node in &self.nodes {
            mls_write_vec(&mut body, &node.encryption_key);
            let mut secrets = Vec::new();
            for (kem_output, ciphertext) in
                &node.encrypted_path_secrets
            {
                mls_write_vec(&mut secrets, kem_output);
                mls_write_vec(&mut secrets, ciphertext);
            }
            mls_write_vec(&mut body, &secrets);
        }
        mls_write_vec(out, &body);
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<UpdatePath, String> {
        let leaf_node = LeafNode::read(reader)?;
        let mut sub = reader.vec_reader()?;
        let mut nodes = Vec::new();
        while sub.remaining() > 0 {
            let encryption_key = sub.vec_bytes()?;
            let mut secrets_reader = sub.vec_reader()?;
            let mut encrypted_path_secrets = Vec::new();
            while secrets_reader.remaining() > 0 {
                let kem_output = secrets_reader.vec_bytes()?;
                let ciphertext = secrets_reader.vec_bytes()?;
                encrypted_path_secrets.push((kem_output, ciphertext));
            }
            nodes.push(UpdatePathNode {
                encryption_key,
                encrypted_path_secrets,
            });
        }
        Ok(UpdatePath { leaf_node, nodes })
    }
}

// 📌 Commit
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ProposalOrRef {
    Proposal(Proposal),
    Reference(Vec<u8>),
}

// 💡 Commit本体
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Commit {
    pub(crate) proposals: Vec<ProposalOrRef>,
    pub(crate) path: Option<UpdatePath>,
}

impl Commit {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        let mut body = Vec::new();
        for proposal in &self.proposals {
            match proposal {
                ProposalOrRef::Proposal(proposal) => {
                    body.push(1);
                    proposal.write(&mut body);
                }
                ProposalOrRef::Reference(reference) => {
                    body.push(2);
                    mls_write_vec(&mut body, reference);
                }
            }
        }
        mls_write_vec(out, &body);
        match &self.path {
            None => out.push(0),
            Some(path) => {
                out.push(1);
                path.write(out);
            }
        }
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<Commit, String> {
        let mut sub = reader.vec_reader()?;
        let mut proposals = Vec::new();
        while sub.remaining() > 0 {
            match sub.u8()? {
                1 => proposals.push(ProposalOrRef::Proposal(
                    Proposal::read(&mut sub)?,
                )),
                2 => proposals.push(ProposalOrRef::Reference(
                    sub.vec_bytes()?,
                )),
                other => {
                    return Err(format!(
                        "ProposalOrRef種別 {} は使えません。",
                        other
                    ))
                }
            }
        }
        let path = match reader.u8()? {
            0 => None,
            1 => Some(UpdatePath::read(reader)?),
            other => {
                return Err(format!(
                    "optionalのpresent値 {} は不正です。",
                    other
                ))
            }
        };
        Ok(Commit { proposals, path })
    }
}

// 📌 送信者
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sender {
    Member(u32),
    External(u32),
    NewMemberProposal,
    NewMemberCommit,
}

impl Sender {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Sender::Member(leaf_index) => {
                out.push(1);
                out.extend_from_slice(&leaf_index.to_be_bytes());
            }
            Sender::External(sender_index) => {
                out.push(2);
                out.extend_from_slice(&sender_index.to_be_bytes());
            }
            Sender::NewMemberProposal => out.push(3),
            Sender::NewMemberCommit => out.push(4),
        }
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<Sender, String> {
        match reader.u8()? {
            1 => Ok(Sender::Member(reader.u32()?)),
            2 => Ok(Sender::External(reader.u32()?)),
            3 => Ok(Sender::NewMemberProposal),
            4 => Ok(Sender::NewMemberCommit),
            other => Err(format!(
                "MLS sender種別 {} は使えません。",
                other
            )),
        }
    }
}

// 📌 FramedContentの中身
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Content {
    Proposal(Proposal),
    Commit(Commit),
}

// 📌 FramedContent
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FramedContent {
    pub(crate) group_id: Vec<u8>,
    pub(crate) epoch: u64,
    pub(crate) sender: Sender,
    pub(crate) authenticated_data: Vec<u8>,
    pub(crate) content: Content,
}

impl FramedContent {
    // 💡 書く
    fn write(&self, out: &mut Vec<u8>) {
        mls_write_vec(out, &self.group_id);
        out.extend_from_slice(&self.epoch.to_be_bytes());
        self.sender.write(out);
        mls_write_vec(out, &self.authenticated_data);
        match &self.content {
            Content::Proposal(proposal) => {
                out.push(2);
                proposal.write(out);
            }
            Content::Commit(commit) => {
                out.push(3);
                commit.write(out);
            }
        }
    }

    // 💡 読む
    fn read(reader: &mut Reader) -> Result<FramedContent, String> {
        let group_id = reader.vec_bytes()?;
        let epoch = reader.u64()?;
        let sender = Sender::read(reader)?;
        let authenticated_data = reader.vec_bytes()?;
        let content = match reader.u8()? {
            2 => Content::Proposal(Proposal::read(reader)?),
            3 => Content::Commit(Commit::read(reader)?),
            other => {
                return Err(format!(
                    "MLS content種別 {} はDAVEでは使えません。",
                    other
                ))
            }
        };
        Ok(FramedContent {
            group_id,
            epoch,
            sender,
            authenticated_data,
            content,
        })
    }

    // 💡 FramedContentTBSを書く
    fn write_tbs(
        &self,
        out: &mut Vec<u8>,
        group_context: Option<&GroupContext>,
    ) {
        out.extend_from_slice(&MLS_VERSION.to_be_bytes());
        out.extend_from_slice(&WIRE_PUBLIC.to_be_bytes());
        self.write(out);
        if matches!(
            self.sender,
            Sender::Member(_) | Sender::NewMemberCommit
        ) {
            if let Some(context) = group_context {
                context.write(out);
            }
        }
    }
}

// 📌 AuthenticatedContent（PublicMessageの中身）
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuthenticatedContent {
    pub(crate) content: FramedContent,
    pub(crate) signature: Vec<u8>,
    pub(crate) confirmation_tag: Option<Vec<u8>>,
    pub(crate) membership_tag: Option<Vec<u8>>,
}

impl AuthenticatedContent {
    // 💡 auth部分を書く
    fn write_auth(&self, out: &mut Vec<u8>) {
        mls_write_vec(out, &self.signature);
        if matches!(self.content.content, Content::Commit(_)) {
            mls_write_vec(
                out,
                self.confirmation_tag.as_deref().unwrap_or(&[]),
            );
        }
    }

    // 💡 AuthenticatedContentとして符号化する（ProposalRef用）
    pub(crate) fn encode_authenticated(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&WIRE_PUBLIC.to_be_bytes());
        self.content.write(&mut out);
        self.write_auth(&mut out);
        out
    }

    // 💡 MLSMessage（PublicMessage）として符号化する
    pub(crate) fn encode_mls_message(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&MLS_VERSION.to_be_bytes());
        out.extend_from_slice(&WIRE_PUBLIC.to_be_bytes());
        self.content.write(&mut out);
        self.write_auth(&mut out);
        if matches!(self.content.sender, Sender::Member(_)) {
            mls_write_vec(
                &mut out,
                self.membership_tag.as_deref().unwrap_or(&[]),
            );
        }
        out
    }

    // 💡 MLSMessage（PublicMessage）を1件読む
    pub(crate) fn decode_mls_message(
        bytes: &[u8],
    ) -> Result<AuthenticatedContent, String> {
        let (content, consumed) =
            Self::decode_mls_message_prefix(bytes)?;
        if consumed != bytes.len() {
            return Err(
                "MLSMessageの末尾に余分なバイトがあります。"
                    .to_string(),
            );
        }
        Ok(content)
    }

    // 💡 連結されたMLSMessage列から先頭1件と消費長を読む
    pub(crate) fn decode_mls_message_prefix(
        bytes: &[u8],
    ) -> Result<(AuthenticatedContent, usize), String> {
        let mut reader = Reader::new(bytes);
        let version = reader.u16()?;
        let wire_format = reader.u16()?;
        if version != MLS_VERSION {
            return Err(format!(
                "MLS版 {} は使えません（1のみ）。",
                version
            ));
        }
        if wire_format != WIRE_PUBLIC {
            return Err(format!(
                "MLS wire format {} はDAVEでは使えません（PublicMessageのみ）。",
                wire_format
            ));
        }
        let content = FramedContent::read(&mut reader)?;
        let signature = reader.vec_bytes()?;
        let confirmation_tag =
            if matches!(content.content, Content::Commit(_)) {
                Some(reader.vec_bytes()?)
            } else {
                None
            };
        let membership_tag =
            if matches!(content.sender, Sender::Member(_)) {
                Some(reader.vec_bytes()?)
            } else {
                None
            };
        let consumed = reader.pos;
        Ok((
            AuthenticatedContent {
                content,
                signature,
                confirmation_tag,
                membership_tag,
            },
            consumed,
        ))
    }

    // 💡 署名を検証する
    pub(crate) fn verify_signature(
        &self,
        signature_key: &[u8],
        group_context: Option<&GroupContext>,
    ) -> Result<(), String> {
        let mut tbs = Vec::new();
        self.content.write_tbs(&mut tbs, group_context);
        verify_with_label(
            signature_key,
            "FramedContentTBS",
            &tbs,
            &self.signature,
        )
    }

    // 💡 membership_tagを計算する
    pub(crate) fn compute_membership_tag(
        &self,
        membership_key: &[u8],
        group_context: &GroupContext,
    ) -> Vec<u8> {
        let mut tbm = Vec::new();
        self.content.write_tbs(&mut tbm, Some(group_context));
        self.write_auth(&mut tbm);
        hmac_sha256(membership_key, &tbm).to_vec()
    }
}

// 📌 GroupInfo
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupInfo {
    pub(crate) group_context: GroupContext,
    pub(crate) extensions: Vec<Extension>,
    pub(crate) confirmation_tag: Vec<u8>,
    pub(crate) signer: u32,
    pub(crate) signature: Vec<u8>,
}

impl GroupInfo {
    // 💡 署名対象を書く
    fn write_tbs(&self, out: &mut Vec<u8>) {
        self.group_context.write(out);
        write_extensions(out, &self.extensions);
        mls_write_vec(out, &self.confirmation_tag);
        out.extend_from_slice(&self.signer.to_be_bytes());
    }

    // 💡 符号化する
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write_tbs(&mut out);
        mls_write_vec(&mut out, &self.signature);
        out
    }

    // 💡 読む
    pub(crate) fn decode(bytes: &[u8]) -> Result<GroupInfo, String> {
        let mut reader = Reader::new(bytes);
        let group_context = GroupContext::read(&mut reader)?;
        let extensions = read_extensions(&mut reader)?;
        let confirmation_tag = reader.vec_bytes()?;
        let signer = reader.u32()?;
        let signature = reader.vec_bytes()?;
        reader.ensure_done("GroupInfo")?;
        Ok(GroupInfo {
            group_context,
            extensions,
            confirmation_tag,
            signer,
            signature,
        })
    }

    // 💡 署名する
    pub(crate) fn sign(
        &mut self,
        signature_secret: &[u8],
    ) -> Result<(), String> {
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs);
        self.signature =
            sign_with_label(signature_secret, "GroupInfoTBS", &tbs)?;
        Ok(())
    }

    // 💡 署名を検証する
    pub(crate) fn verify(&self, signature_key: &[u8]) -> Result<(), String> {
        let mut tbs = Vec::new();
        self.write_tbs(&mut tbs);
        verify_with_label(
            signature_key,
            "GroupInfoTBS",
            &tbs,
            &self.signature,
        )
    }
}

// 📌 Welcome
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Welcome {
    pub(crate) secrets: Vec<(Vec<u8>, Vec<u8>, Vec<u8>)>,
    pub(crate) encrypted_group_info: Vec<u8>,
}

impl Welcome {
    // 💡 符号化する（Welcome本体。op 28・30の末尾に置く）
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&MLS_CIPHER_SUITE.to_be_bytes());
        let mut body = Vec::new();
        for (reference, kem_output, ciphertext) in &self.secrets {
            mls_write_vec(&mut body, reference);
            mls_write_vec(&mut body, kem_output);
            mls_write_vec(&mut body, ciphertext);
        }
        mls_write_vec(&mut out, &body);
        mls_write_vec(&mut out, &self.encrypted_group_info);
        out
    }

    // 💡 読む
    pub(crate) fn decode(bytes: &[u8]) -> Result<Welcome, String> {
        let mut reader = Reader::new(bytes);
        let cipher_suite = reader.u16()?;
        if cipher_suite != MLS_CIPHER_SUITE {
            return Err(format!(
                "Welcomeのciphersuite {} はDAVEでは使えません。",
                cipher_suite
            ));
        }
        let mut sub = reader.vec_reader()?;
        let mut secrets = Vec::new();
        while sub.remaining() > 0 {
            let reference = sub.vec_bytes()?;
            let kem_output = sub.vec_bytes()?;
            let ciphertext = sub.vec_bytes()?;
            secrets.push((reference, kem_output, ciphertext));
        }
        let encrypted_group_info = reader.vec_bytes()?;
        reader.ensure_done("Welcome")?;
        Ok(Welcome {
            secrets,
            encrypted_group_info,
        })
    }
}

// 💡 GroupSecretsを書く（PSKなし）
fn encode_group_secrets(
    joiner_secret: &[u8],
    path_secret: Option<&[u8]>,
) -> Vec<u8> {
    let mut out = Vec::new();
    mls_write_vec(&mut out, joiner_secret);
    match path_secret {
        None => out.push(0),
        Some(secret) => {
            out.push(1);
            mls_write_vec(&mut out, secret);
        }
    }
    mls_write_vec(&mut out, &[]);
    out
}

// 💡 GroupSecretsを読む（PSKありは明示エラー）
fn decode_group_secrets(
    bytes: &[u8],
) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    let mut reader = Reader::new(bytes);
    let joiner_secret = reader.vec_bytes()?;
    let path_secret = match reader.u8()? {
        0 => None,
        1 => Some(reader.vec_bytes()?),
        other => {
            return Err(format!(
                "optionalのpresent値 {} は不正です。",
                other
            ))
        }
    };
    let psks = reader.vec_bytes()?;
    if !psks.is_empty() {
        return Err(
            "PSK付きWelcomeはDAVEでは使えません。".to_string(),
        );
    }
    reader.ensure_done("GroupSecrets")?;
    Ok((joiner_secret, path_secret))
}

// 📌 鍵スケジュール（RFC 9420 §8）
#[derive(Clone)]
pub(crate) struct EpochSecrets {
    pub(crate) init_secret: Vec<u8>,
    pub(crate) exporter_secret: Vec<u8>,
    pub(crate) epoch_authenticator: Vec<u8>,
    pub(crate) membership_key: Vec<u8>,
    pub(crate) confirmation_key: Vec<u8>,
    pub(crate) sender_data_secret: Vec<u8>,
    pub(crate) encryption_secret: Vec<u8>,
}

// 💡 epoch_secretから各秘密を導く
fn secrets_from_epoch_secret(
    epoch_secret: &[u8],
) -> Result<EpochSecrets, String> {
    Ok(EpochSecrets {
        init_secret: derive_secret(epoch_secret, "init")?,
        exporter_secret: derive_secret(epoch_secret, "exporter")?,
        epoch_authenticator: derive_secret(
            epoch_secret,
            "authentication",
        )?,
        membership_key: derive_secret(epoch_secret, "membership")?,
        confirmation_key: derive_secret(epoch_secret, "confirm")?,
        sender_data_secret: derive_secret(
            epoch_secret,
            "sender data",
        )?,
        encryption_secret: derive_secret(epoch_secret, "encryption")?,
    })
}

// 💡 joiner_secretからwelcome_secretとepoch秘密を導く
fn secrets_from_joiner(
    joiner_secret: &[u8],
    group_context: &GroupContext,
) -> Result<(Vec<u8>, EpochSecrets), String> {
    // 💡 PSKなしのため psk_secret はゼロ32バイト
    let member_secret =
        hkdf_extract(joiner_secret, &[0u8; 32]);
    let welcome_secret =
        derive_secret(&member_secret, "welcome")?;
    let epoch_secret = expand_with_label(
        &member_secret,
        "epoch",
        &group_context.encode(),
        32,
    )?;
    Ok((
        welcome_secret,
        secrets_from_epoch_secret(&epoch_secret)?,
    ))
}

// 💡 前epochのinit_secretとcommit_secretから導く
fn secrets_from_commit(
    init_secret_prev: &[u8],
    commit_secret: &[u8],
    group_context: &GroupContext,
) -> Result<(Vec<u8>, Vec<u8>, EpochSecrets), String> {
    let intermediate =
        hkdf_extract(init_secret_prev, commit_secret);
    let joiner_secret = expand_with_label(
        &intermediate,
        "joiner",
        &group_context.encode(),
        32,
    )?;
    let (welcome_secret, secrets) =
        secrets_from_joiner(&joiner_secret, group_context)?;
    Ok((joiner_secret, welcome_secret, secrets))
}

// 💡 MLS-Exporter（RFC 9420 §8.5）
pub(crate) fn mls_exporter(
    exporter_secret: &[u8],
    label: &str,
    context: &[u8],
    len: usize,
) -> Result<Vec<u8>, String> {
    let derived = derive_secret(exporter_secret, label)?;
    expand_with_label(
        &derived,
        "exported",
        &sha256(context),
        len,
    )
}

// 💡 interim transcript hashの更新
fn interim_hash(
    confirmed: &[u8],
    confirmation_tag: &[u8],
) -> Vec<u8> {
    let mut input = confirmed.to_vec();
    mls_write_vec(&mut input, confirmation_tag);
    sha256(&input).to_vec()
}

// 📌 木の計算（RFC 9420 §4.1、配列形式）
// 💡 レベル（葉は0）
pub(crate) fn tree_level(node: usize) -> usize {
    let mut level = 0;
    let mut value = node;
    while value & 1 == 1 {
        level += 1;
        value >>= 1;
    }
    level
}

// 💡 葉数からノード数
pub(crate) fn tree_node_count(leaf_count: usize) -> usize {
    if leaf_count == 0 {
        0
    } else {
        2 * leaf_count - 1
    }
}

// 💡 根ノード
pub(crate) fn tree_root(leaf_count: usize) -> usize {
    let mut node = 0;
    while node < tree_node_count(leaf_count) {
        let parent = tree_parent(node);
        if parent >= tree_node_count(leaf_count) {
            break;
        }
        node = parent;
    }
    node
}

// 💡 親ノード
pub(crate) fn tree_parent(node: usize) -> usize {
    let level = tree_level(node);
    if (node >> (level + 1)) & 1 == 0 {
        node + (1usize << level)
    } else {
        node - (1usize << level)
    }
}

// 💡 左の子
pub(crate) fn tree_left(node: usize) -> usize {
    let level = tree_level(node);
    node - (1usize << (level - 1))
}

// 💡 右の子
pub(crate) fn tree_right(node: usize) -> usize {
    let level = tree_level(node);
    node + (1usize << (level - 1))
}

// 💡 兄弟ノード
pub(crate) fn tree_sibling(node: usize) -> usize {
    let parent = tree_parent(node);
    if node < parent {
        tree_right(parent)
    } else {
        tree_left(parent)
    }
}

// 💡 葉の直接経路（親を下から上へ）
pub(crate) fn direct_path(
    leaf_index: u32,
    leaf_count: usize,
) -> Vec<usize> {
    let mut path = Vec::new();
    let mut node = leaf_index as usize * 2;
    loop {
        let parent = tree_parent(node);
        if parent >= tree_node_count(leaf_count) {
            break;
        }
        path.push(parent);
        node = parent;
    }
    path
}

// 💡 ノードが葉の祖先かどうか
fn is_ancestor(node: usize, leaf_index: u32) -> bool {
    let level = tree_level(node);
    if level == 0 {
        return node == leaf_index as usize * 2;
    }
    let span = 1usize << level;
    let first_leaf = (node - (span - 1)) / 2;
    (leaf_index as usize) >= first_leaf
        && (leaf_index as usize) < first_leaf + span
}

// 💡 2葉の最小共通祖先
fn lowest_common_ancestor(
    leaf_a: u32,
    leaf_b: u32,
    leaf_count: usize,
) -> usize {
    let path_a = direct_path(leaf_a, leaf_count);
    let mut node = leaf_b as usize * 2;
    loop {
        if path_a.contains(&node) || node == leaf_a as usize * 2 {
            return node;
        }
        let parent = tree_parent(node);
        if parent >= tree_node_count(leaf_count) {
            return node;
        }
        node = parent;
    }
}

// 📌 ラチェット木
#[derive(Clone)]
pub(crate) struct RatchetTree {
    pub(crate) nodes: Vec<Option<Node>>,
    // 💡 自分が知るHPKE秘密鍵（ノード番号→秘密鍵）
    pub(crate) private_keys: HashMap<usize, Vec<u8>>,
}

impl RatchetTree {
    // 💡 葉数
    pub(crate) fn leaf_count(&self) -> usize {
        self.nodes.len().div_ceil(2)
    }

    // 💡 葉ノード
    pub(crate) fn leaf(&self, leaf_index: u32) -> Option<&LeafNode> {
        match self.nodes.get(leaf_index as usize * 2) {
            Some(Some(Node::Leaf(leaf))) => Some(leaf),
            _ => None,
        }
    }

    // 💡 メンバー一覧（葉番号・ユーザーID）
    pub(crate) fn members(&self) -> Vec<(u32, u64)> {
        let mut out = Vec::new();
        for leaf_index in 0..self.leaf_count() {
            if let Some(leaf) = self.leaf(leaf_index as u32) {
                out.push((leaf_index as u32, leaf.user_id()));
            }
        }
        out
    }

    // 💡 resolution（RFC 9420 §4.1.1）
    pub(crate) fn resolution(
        &self,
        node: usize,
        exclude_leaves: &[u32],
    ) -> Vec<usize> {
        match self.nodes.get(node) {
            Some(Some(Node::Leaf(_))) => {
                if exclude_leaves.contains(&((node / 2) as u32)) {
                    vec![]
                } else {
                    vec![node]
                }
            }
            Some(Some(Node::Parent(parent))) => {
                let mut out = vec![node];
                for leaf in &parent.unmerged_leaves {
                    if !exclude_leaves.contains(leaf) {
                        out.push(*leaf as usize * 2);
                    }
                }
                out
            }
            _ => {
                if tree_level(node) == 0 {
                    vec![]
                } else {
                    let mut out = self.resolution(
                        tree_left(node),
                        exclude_leaves,
                    );
                    out.extend(self.resolution(
                        tree_right(node),
                        exclude_leaves,
                    ));
                    out
                }
            }
        }
    }

    // 💡 フィルタ済み直接経路（copath resolutionが空でない親）
    pub(crate) fn filtered_direct_path(
        &self,
        leaf_index: u32,
    ) -> Vec<usize> {
        let mut out = Vec::new();
        let mut node = leaf_index as usize * 2;
        for parent in direct_path(leaf_index, self.leaf_count()) {
            let copath = if node < parent {
                tree_right(parent)
            } else {
                tree_left(parent)
            };
            if !self.resolution(copath, &[]).is_empty() {
                out.push(parent);
            }
            node = parent;
        }
        out
    }

    // 💡 木ハッシュ（RFC 9420 §7.8）
    pub(crate) fn tree_hash(&self, node: usize) -> Vec<u8> {
        let mut input = Vec::new();
        if tree_level(node) == 0 {
            input.push(1);
            input.extend_from_slice(
                &((node / 2) as u32).to_be_bytes(),
            );
            match self.nodes.get(node) {
                Some(Some(Node::Leaf(leaf))) => {
                    input.push(1);
                    leaf.write(&mut input);
                }
                _ => input.push(0),
            }
        } else {
            input.push(2);
            match self.nodes.get(node) {
                Some(Some(Node::Parent(parent))) => {
                    input.push(1);
                    parent.write(&mut input);
                }
                _ => input.push(0),
            }
            let left_hash = self.tree_hash(tree_left(node));
            let right_hash = self.tree_hash(tree_right(node));
            mls_write_vec(&mut input, &left_hash);
            mls_write_vec(&mut input, &right_hash);
        }
        sha256(&input).to_vec()
    }

    // 💡 根の木ハッシュ
    pub(crate) fn root_hash(&self) -> Vec<u8> {
        self.tree_hash(tree_root(self.leaf_count()))
    }

    // 💡 親ハッシュ値（RFC 9420 §7.9。対象葉への経路で計算）
    fn parent_hash_value(
        &self,
        parent_node: usize,
        descendant_leaf: u32,
    ) -> Option<Vec<u8>> {
        let parent = match self.nodes.get(parent_node) {
            Some(Some(Node::Parent(parent))) => parent,
            _ => return None,
        };
        let left = tree_left(parent_node);
        let right = tree_right(parent_node);
        let sibling = if is_ancestor(left, descendant_leaf) {
            right
        } else {
            left
        };
        // 💡 original sibling tree hash（unmerged葉を空白化）
        let mut modified = self.clone();
        for leaf in &parent.unmerged_leaves {
            let node_index = *leaf as usize * 2;
            if node_index < modified.nodes.len() {
                modified.nodes[node_index] = None;
            }
            for node in modified.nodes.iter_mut() {
                if let Some(Node::Parent(other)) = node {
                    other
                        .unmerged_leaves
                        .retain(|entry| entry != leaf);
                }
            }
        }
        let sibling_hash = modified.tree_hash(sibling);
        let mut input = Vec::new();
        mls_write_vec(&mut input, &parent.encryption_key);
        mls_write_vec(&mut input, &parent.parent_hash);
        mls_write_vec(&mut input, &sibling_hash);
        Some(sha256(&input).to_vec())
    }

    // 💡 木を右へ拡張する（葉数を2倍）
    fn extend(&mut self) {
        let old_count = self.nodes.len();
        let new_count = old_count * 2 + 1;
        self.nodes.resize(new_count, None);
    }

    // 💡 右部分木が空なら切り詰める
    fn truncate(&mut self) {
        while self.leaf_count() > 1 {
            let root = tree_root(self.leaf_count());
            let right = tree_right(root);
            if self.resolution(right, &[]).is_empty()
                && !matches!(
                    self.nodes.get(right),
                    Some(Some(_))
                )
            {
                let new_count = (self.leaf_count() / 2) * 2 - 1;
                self.nodes.truncate(new_count);
                self.private_keys
                    .retain(|node, _| *node < new_count);
            } else {
                break;
            }
        }
    }

    // 💡 Add提案を適用し、追加した葉番号を返す
    fn apply_add(&mut self, key_package: &KeyPackage) -> u32 {
        let mut leaf_index = None;
        for index in 0..self.leaf_count() {
            if self.leaf(index as u32).is_none()
                && self.nodes[index * 2].is_none()
            {
                leaf_index = Some(index as u32);
                break;
            }
        }
        let leaf_index = match leaf_index {
            Some(index) => index,
            None => {
                let index = self.leaf_count() as u32;
                self.extend();
                index
            }
        };
        // 💡 非空白の祖先へunmergedとして登録する
        for parent in direct_path(leaf_index, self.leaf_count()) {
            if let Some(Some(Node::Parent(node))) =
                self.nodes.get_mut(parent)
            {
                if !node.unmerged_leaves.contains(&leaf_index) {
                    node.unmerged_leaves.push(leaf_index);
                    node.unmerged_leaves.sort_unstable();
                }
            }
        }
        self.nodes[leaf_index as usize * 2] =
            Some(Node::Leaf(key_package.leaf_node.clone()));
        leaf_index
    }

    // 💡 Remove提案を適用する
    fn apply_remove(&mut self, leaf_index: u32) -> Result<(), String> {
        if self.leaf(leaf_index).is_none() {
            return Err(format!(
                "Remove提案の葉{}は存在しません。",
                leaf_index
            ));
        }
        self.nodes[leaf_index as usize * 2] = None;
        self.private_keys
            .remove(&(leaf_index as usize * 2));
        for parent in direct_path(leaf_index, self.leaf_count()) {
            self.nodes[parent] = None;
            self.private_keys.remove(&parent);
        }
        // 💡 他ノードのunmergedからも外す
        for node in self.nodes.iter_mut() {
            if let Some(Node::Parent(parent)) = node {
                parent
                    .unmerged_leaves
                    .retain(|entry| *entry != leaf_index);
            }
        }
        self.truncate();
        Ok(())
    }

    // 💡 ratchet_tree拡張として符号化する
    fn encode_extension(&self) -> Extension {
        let mut body = Vec::new();
        for node in &self.nodes {
            match node {
                None => body.push(0),
                Some(node) => {
                    body.push(1);
                    node.write(&mut body);
                }
            }
        }
        let mut data = Vec::new();
        mls_write_vec(&mut data, &body);
        Extension {
            extension_type: EXT_RATCHET_TREE,
            data,
        }
    }

    // 💡 ratchet_tree拡張から読む
    fn decode_extension(data: &[u8]) -> Result<RatchetTree, String> {
        let mut reader = Reader::new(data);
        let mut sub = reader.vec_reader()?;
        let mut nodes = Vec::new();
        while sub.remaining() > 0 {
            match sub.u8()? {
                0 => nodes.push(None),
                1 => nodes.push(Some(Node::read(&mut sub)?)),
                other => {
                    return Err(format!(
                        "optionalのpresent値 {} は不正です。",
                        other
                    ))
                }
            }
        }
        reader.ensure_done("ratchet_tree拡張")?;
        if nodes.is_empty() || nodes.len() % 2 == 0 {
            return Err(
                "ratchet_treeのノード数が不正です。".to_string(),
            );
        }
        if nodes.len() > 2 * 65536 - 1 {
            return Err("ratchet_treeが大きすぎます。".to_string());
        }
        // 💡 葉位置にParent・親位置にLeafが来ていないか確認
        for (index, node) in nodes.iter().enumerate() {
            match node {
                Some(Node::Leaf(_)) if index % 2 != 0 => {
                    return Err(
                        "ratchet_treeの葉位置が不正です。"
                            .to_string(),
                    )
                }
                Some(Node::Parent(_)) if index % 2 == 0 => {
                    return Err(
                        "ratchet_treeの親位置が不正です。"
                            .to_string(),
                    )
                }
                _ => {}
            }
        }
        Ok(RatchetTree {
            nodes,
            private_keys: HashMap::new(),
        })
    }

    // 💡 木全体の妥当性を検証する（Welcome受信時）
    fn validate(&self, group_id: &[u8]) -> Result<(), String> {
        let mut identities = Vec::new();
        let mut encryption_keys = Vec::new();
        let mut signature_keys = Vec::new();
        for leaf_index in 0..self.leaf_count() {
            if let Some(leaf) = self.leaf(leaf_index as u32) {
                let context = if leaf.source == 1 {
                    None
                } else {
                    Some((group_id, leaf_index as u32))
                };
                leaf.validate(context)?;
                if identities.contains(&leaf.identity) {
                    return Err(
                        "ラチェット木に同じユーザーIDの葉が複数あります。"
                            .to_string(),
                    );
                }
                identities.push(leaf.identity.clone());
                if encryption_keys.contains(&leaf.encryption_key) {
                    return Err(
                        "ラチェット木に同じencryption_keyが複数あります。"
                            .to_string(),
                    );
                }
                encryption_keys.push(leaf.encryption_key.clone());
                if signature_keys.contains(&leaf.signature_key) {
                    return Err(
                        "ラチェット木に同じsignature_keyが複数あります。"
                            .to_string(),
                    );
                }
                signature_keys.push(leaf.signature_key.clone());
            }
        }
        for (index, node) in self.nodes.iter().enumerate() {
            if let Some(Node::Parent(parent)) = node {
                p256_validate_public_key(&parent.encryption_key)?;
                if encryption_keys.contains(&parent.encryption_key) {
                    return Err(
                        "ラチェット木に同じencryption_keyが複数あります。"
                            .to_string(),
                    );
                }
                encryption_keys.push(parent.encryption_key.clone());
                let mut sorted = parent.unmerged_leaves.clone();
                sorted.sort_unstable();
                sorted.dedup();
                if sorted != parent.unmerged_leaves {
                    return Err(
                        "unmerged_leavesは昇順・重複なしにしてください。"
                            .to_string(),
                    );
                }
                for leaf in &parent.unmerged_leaves {
                    if self.leaf(*leaf).is_none()
                        || !is_ancestor(index, *leaf)
                    {
                        return Err(
                            "unmerged_leavesが子孫の葉を指していません。"
                                .to_string(),
                        );
                    }
                    // 💡 途中の非空白祖先にも登録があること
                    for ancestor in
                        direct_path(*leaf, self.leaf_count())
                    {
                        if ancestor == index {
                            break;
                        }
                        if let Some(Some(Node::Parent(other))) =
                            self.nodes.get(ancestor)
                        {
                            if !other
                                .unmerged_leaves
                                .contains(leaf)
                            {
                                return Err(
                                    "unmerged_leavesの登録が途中で欠けています。"
                                        .to_string(),
                                );
                            }
                        }
                    }
                }
            }
        }
        self.validate_parent_hashes()
    }

    // 💡 親ハッシュの連鎖を検証する（RFC 9420 §7.9.2）
    fn validate_parent_hashes(&self) -> Result<(), String> {
        let mut covered: HashMap<usize, usize> = HashMap::new();
        for leaf_index in 0..self.leaf_count() {
            let leaf = match self.leaf(leaf_index as u32) {
                Some(leaf) if leaf.source == 3 => leaf,
                _ => continue,
            };
            let mut expected =
                leaf.parent_hash.clone().unwrap_or_default();
            let mut child_node = leaf_index * 2;
            for parent in
                direct_path(leaf_index as u32, self.leaf_count())
            {
                let parent_node = match self.nodes.get(parent) {
                    Some(Some(Node::Parent(node))) => node,
                    _ => continue,
                };
                let value = self
                    .parent_hash_value(parent, leaf_index as u32)
                    .ok_or_else(|| {
                        "親ハッシュを計算できませんでした。"
                            .to_string()
                    })?;
                if value != expected {
                    // 💡 この葉の連鎖はここで終わる
                    break;
                }
                // 💡 子側resolutionに直下ノードが含まれること
                let left = tree_left(parent);
                let right = tree_right(parent);
                let child_subtree =
                    if is_ancestor(left, leaf_index as u32) {
                        left
                    } else {
                        right
                    };
                if !self
                    .resolution(child_subtree, &[])
                    .contains(&child_node)
                {
                    break;
                }
                *covered.entry(parent).or_insert(0) += 1;
                expected = parent_node.parent_hash.clone();
                child_node = parent;
            }
        }
        for (index, node) in self.nodes.iter().enumerate() {
            if matches!(node, Some(Node::Parent(_))) {
                match covered.get(&index) {
                    Some(1) => {}
                    _ => {
                        return Err(
                            "ラチェット木の親ノードが親ハッシュで認証されていません。"
                                .to_string(),
                        )
                    }
                }
            }
        }
        Ok(())
    }
}

// 📌 キャッシュ済み提案
#[derive(Clone)]
struct CachedProposal {
    reference: Vec<u8>,
    proposal: Proposal,
}

// 📌 MLSグループ状態
#[derive(Clone)]
pub(crate) struct MlsGroup {
    pub(crate) group_id: Vec<u8>,
    pub(crate) epoch: u64,
    pub(crate) tree: RatchetTree,
    pub(crate) own_leaf: u32,
    pub(crate) own_user_id: u64,
    signature_secret: Vec<u8>,
    external_sender: ExternalSender,
    confirmed_transcript_hash: Vec<u8>,
    interim_transcript_hash: Vec<u8>,
    secrets: EpochSecrets,
    proposals: Vec<CachedProposal>,
}

// 💡 Commit処理結果
pub(crate) struct CommitOutcome {
    pub(crate) added_user_ids: Vec<u64>,
    pub(crate) removed_user_ids: Vec<u64>,
    pub(crate) own_removed: bool,
}

// 💡 Commit作成結果
pub(crate) struct CreatedCommit {
    pub(crate) commit_message: Vec<u8>,
    pub(crate) welcome: Option<Vec<u8>>,
    pub(crate) pending_group: MlsGroup,
    pub(crate) added_user_ids: Vec<u64>,
    pub(crate) removed_user_ids: Vec<u64>,
}

impl MlsGroup {
    // 💡 現在のGroupContext
    pub(crate) fn group_context(&self) -> GroupContext {
        GroupContext {
            group_id: self.group_id.clone(),
            epoch: self.epoch,
            tree_hash: self.tree.root_hash(),
            confirmed_transcript_hash: self
                .confirmed_transcript_hash
                .clone(),
            extensions: vec![self.external_sender.to_extension()],
        }
    }

    // 💡 メンバー一覧
    pub(crate) fn members(&self) -> Vec<(u32, u64)> {
        self.tree.members()
    }

    // 💡 epoch authenticator
    pub(crate) fn epoch_authenticator(&self) -> &[u8] {
        &self.secrets.epoch_authenticator
    }

    // 💡 MLS-Exporter
    pub(crate) fn export_secret(
        &self,
        label: &str,
        context: &[u8],
        len: usize,
    ) -> Result<Vec<u8>, String> {
        mls_exporter(&self.secrets.exporter_secret, label, context, len)
    }

    // 💡 1人グループを作成する（epoch 0）
    pub(crate) fn create(
        group_id: Vec<u8>,
        own_user_id: u64,
        signature_secret: Vec<u8>,
        external_sender: ExternalSender,
    ) -> Result<MlsGroup, String> {
        let (leaf_secret, leaf_key) = hpke_generate_key_pair()?;
        let mut leaf = LeafNode {
            encryption_key: leaf_key,
            signature_key: p256_public_key(&signature_secret)?,
            identity: own_user_id.to_be_bytes().to_vec(),
            capabilities: Capabilities::dave_default(),
            source: 1,
            lifetime: Some((0, u64::MAX)),
            parent_hash: None,
            extensions: vec![],
            signature: vec![],
        };
        leaf.sign(&signature_secret, None)?;
        let mut private_keys = HashMap::new();
        private_keys.insert(0usize, leaf_secret);
        let tree = RatchetTree {
            nodes: vec![Some(Node::Leaf(leaf))],
            private_keys,
        };
        let epoch_secret = random_bytes(32)?;
        let secrets = secrets_from_epoch_secret(&epoch_secret)?;
        let confirmed = Vec::new();
        let confirmation_tag =
            hmac_sha256(&secrets.confirmation_key, &confirmed)
                .to_vec();
        let interim = interim_hash(&confirmed, &confirmation_tag);
        Ok(MlsGroup {
            group_id,
            epoch: 0,
            tree,
            own_leaf: 0,
            own_user_id,
            signature_secret,
            external_sender,
            confirmed_transcript_hash: confirmed,
            interim_transcript_hash: interim,
            secrets,
            proposals: vec![],
        })
    }

    // 💡 外部提案を検証してキャッシュし、参照を返す
    pub(crate) fn cache_external_proposal(
        &mut self,
        message: &[u8],
    ) -> Result<Vec<u8>, String> {
        let authenticated =
            AuthenticatedContent::decode_mls_message(message)?;
        if authenticated.content.group_id != self.group_id {
            return Err(
                "提案のgroup_idが一致しません。".to_string(),
            );
        }
        if authenticated.content.epoch != self.epoch {
            return Err(format!(
                "提案のepoch {} が現在のepoch {} と一致しません。",
                authenticated.content.epoch, self.epoch
            ));
        }
        if authenticated.content.sender != Sender::External(0) {
            return Err(
                "DAVEの提案は外部送信者（音声ゲートウェイ）からだけ受け付けます。"
                    .to_string(),
            );
        }
        if !authenticated
            .content
            .authenticated_data
            .is_empty()
        {
            return Err(
                "提案のauthenticated_dataは空にしてください。"
                    .to_string(),
            );
        }
        let proposal = match &authenticated.content.content {
            Content::Proposal(proposal) => proposal.clone(),
            _ => {
                return Err(
                    "提案メッセージにCommitが入っています。"
                        .to_string(),
                )
            }
        };
        authenticated.verify_signature(
            &self.external_sender.signature_key,
            None,
        )?;
        match &proposal {
            Proposal::Add(key_package) => {
                key_package.validate()?;
            }
            Proposal::Remove(leaf_index) => {
                if self.tree.leaf(*leaf_index).is_none() {
                    return Err(format!(
                        "Remove提案の葉{}は存在しません。",
                        leaf_index
                    ));
                }
            }
        }
        let reference = ref_hash(
            "MLS 1.0 Proposal Reference",
            &authenticated.encode_authenticated(),
        )
        .to_vec();
        if !self
            .proposals
            .iter()
            .any(|cached| cached.reference == reference)
        {
            self.proposals.push(CachedProposal {
                reference: reference.clone(),
                proposal,
            });
        }
        Ok(reference)
    }

    // 💡 キャッシュ済み提案の内容を取り出す
    pub(crate) fn cached_proposal(
        &self,
        reference: &[u8],
    ) -> Option<Proposal> {
        self.proposals
            .iter()
            .find(|cached| cached.reference == reference)
            .map(|cached| cached.proposal.clone())
    }

    // 💡 提案を取り消す
    pub(crate) fn revoke_proposal(&mut self, reference: &[u8]) {
        self.proposals
            .retain(|cached| cached.reference != reference);
    }

    // 💡 キャッシュ済み提案の参照一覧
    pub(crate) fn proposal_references(&self) -> Vec<Vec<u8>> {
        self.proposals
            .iter()
            .map(|cached| cached.reference.clone())
            .collect()
    }

    // 💡 提案一覧を木へ適用する（Remove→Addの順）
    fn apply_proposals(
        &self,
        tree: &mut RatchetTree,
        proposals: &[Proposal],
    ) -> Result<(Vec<(u32, KeyPackage)>, Vec<u64>), String> {
        let mut removed_user_ids = Vec::new();
        for proposal in proposals {
            if let Proposal::Remove(leaf_index) = proposal {
                let user_id = tree
                    .leaf(*leaf_index)
                    .map(|leaf| leaf.user_id())
                    .ok_or_else(|| {
                        format!(
                            "Remove提案の葉{}は存在しません。",
                            leaf_index
                        )
                    })?;
                tree.apply_remove(*leaf_index)?;
                removed_user_ids.push(user_id);
            }
        }
        let mut added = Vec::new();
        for proposal in proposals {
            if let Proposal::Add(key_package) = proposal {
                key_package.validate()?;
                let leaf_index = tree.apply_add(key_package);
                added.push((leaf_index, key_package.clone()));
            }
        }
        // 💡 ユーザーIDの重複確認
        let mut identities = Vec::new();
        for (_, user_id) in tree.members() {
            if identities.contains(&user_id) {
                return Err(
                    "Commit後のグループに同じユーザーIDが複数含まれます。"
                        .to_string(),
                );
            }
            identities.push(user_id);
        }
        Ok((added, removed_user_ids))
    }
}

impl MlsGroup {
    // 💡 Commitを作成する（状態は進めず、pending状態を返す）
    pub(crate) fn create_commit(
        &self,
        references: &[Vec<u8>],
    ) -> Result<CreatedCommit, String> {
        let mut proposals = Vec::new();
        for reference in references {
            let cached = self
                .proposals
                .iter()
                .find(|cached| &cached.reference == reference)
                .ok_or_else(|| {
                    "Commitが参照する提案がキャッシュにありません。"
                        .to_string()
                })?;
            proposals.push(cached.proposal.clone());
        }
        if proposals.iter().any(|proposal| {
            matches!(proposal, Proposal::Remove(leaf) if *leaf == self.own_leaf)
        }) {
            return Err(
                "自分をRemoveするCommitは作れません。".to_string(),
            );
        }
        let mut new_tree = self.tree.clone();
        let (added, removed_user_ids) =
            self.apply_proposals(&mut new_tree, &proposals)?;
        let added_leaves: Vec<u32> =
            added.iter().map(|(leaf, _)| *leaf).collect();
        let added_user_ids: Vec<u64> = added
            .iter()
            .map(|(_, kp)| kp.leaf_node.user_id())
            .collect();

        // 💡 UpdatePathの生成
        let filtered =
            new_tree.filtered_direct_path(self.own_leaf);
        let mut path_secrets: Vec<Vec<u8>> = Vec::new();
        for index in 0..filtered.len() {
            if index == 0 {
                path_secrets.push(random_bytes(32)?);
            } else {
                let next =
                    derive_secret(&path_secrets[index - 1], "path")?;
                path_secrets.push(next);
            }
        }
        let mut node_privates: Vec<Vec<u8>> = Vec::new();
        let mut node_publics: Vec<Vec<u8>> = Vec::new();
        for secret in &path_secrets {
            let node_secret = derive_secret(secret, "node")?;
            let (private, public) =
                hpke_derive_key_pair(&node_secret)?;
            node_privates.push(private);
            node_publics.push(public);
        }
        let (new_leaf_secret, new_leaf_key) =
            hpke_generate_key_pair()?;
        let old_leaf = self
            .tree
            .leaf(self.own_leaf)
            .ok_or_else(|| "自分の葉がありません。".to_string())?
            .clone();
        let mut new_leaf = LeafNode {
            encryption_key: new_leaf_key,
            signature_key: old_leaf.signature_key.clone(),
            identity: old_leaf.identity.clone(),
            capabilities: old_leaf.capabilities.clone(),
            source: 3,
            lifetime: None,
            parent_hash: Some(vec![]),
            extensions: vec![],
            signature: vec![],
        };
        // 💡 直接経路を空白化してからUpdatePathを合流する
        for parent in
            direct_path(self.own_leaf, new_tree.leaf_count())
        {
            new_tree.nodes[parent] = None;
            new_tree.private_keys.remove(&parent);
        }
        for (index, parent) in filtered.iter().enumerate() {
            new_tree.nodes[*parent] = Some(Node::Parent(ParentNode {
                encryption_key: node_publics[index].clone(),
                parent_hash: vec![],
                unmerged_leaves: vec![],
            }));
            new_tree
                .private_keys
                .insert(*parent, node_privates[index].clone());
        }
        new_tree.nodes[self.own_leaf as usize * 2] =
            Some(Node::Leaf(new_leaf.clone()));
        new_tree.private_keys.insert(
            self.own_leaf as usize * 2,
            new_leaf_secret,
        );
        // 💡 親ハッシュを上から計算して埋める
        let mut above_hash: Vec<u8> = Vec::new();
        for parent in filtered.iter().rev() {
            if let Some(Some(Node::Parent(node))) =
                new_tree.nodes.get_mut(*parent)
            {
                node.parent_hash = above_hash.clone();
            }
            above_hash = new_tree
                .parent_hash_value(*parent, self.own_leaf)
                .ok_or_else(|| {
                    "親ハッシュを計算できませんでした。".to_string()
                })?;
        }
        new_leaf.parent_hash = Some(above_hash);
        new_leaf.sign(
            &self.signature_secret,
            Some((&self.group_id, self.own_leaf)),
        )?;
        new_tree.nodes[self.own_leaf as usize * 2] =
            Some(Node::Leaf(new_leaf.clone()));

        // 💡 暫定GroupContextでpath secretを暗号化する
        let provisional = GroupContext {
            group_id: self.group_id.clone(),
            epoch: self.epoch + 1,
            tree_hash: new_tree.root_hash(),
            confirmed_transcript_hash: self
                .confirmed_transcript_hash
                .clone(),
            extensions: vec![self.external_sender.to_extension()],
        };
        let provisional_bytes = provisional.encode();
        let mut update_nodes = Vec::new();
        let mut child_node = self.own_leaf as usize * 2;
        // 💡 filteredは下から上。copathは直接経路の各段で決まる
        let direct =
            direct_path(self.own_leaf, new_tree.leaf_count());
        let mut filtered_iter = filtered.iter().enumerate();
        let mut current_filtered = filtered_iter.next();
        for parent in &direct {
            let copath = if child_node < *parent {
                tree_right(*parent)
            } else {
                tree_left(*parent)
            };
            if let Some((index, filtered_parent)) = current_filtered {
                if filtered_parent == parent {
                    let resolution = new_tree
                        .resolution(copath, &added_leaves);
                    let mut encrypted = Vec::new();
                    for target in resolution {
                        let target_key = new_tree.nodes[target]
                            .as_ref()
                            .map(|node| {
                                node.encryption_key().to_vec()
                            })
                            .ok_or_else(|| {
                                "resolutionのノードが空白です。"
                                    .to_string()
                            })?;
                        encrypted.push(encrypt_with_label(
                            &target_key,
                            "UpdatePathNode",
                            &provisional_bytes,
                            &path_secrets[index],
                        )?);
                    }
                    update_nodes.push(UpdatePathNode {
                        encryption_key: node_publics[index].clone(),
                        encrypted_path_secrets: encrypted,
                    });
                    current_filtered = filtered_iter.next();
                }
            }
            child_node = *parent;
        }

        let commit = Commit {
            proposals: references
                .iter()
                .cloned()
                .map(ProposalOrRef::Reference)
                .collect(),
            path: Some(UpdatePath {
                leaf_node: new_leaf,
                nodes: update_nodes,
            }),
        };
        let content = FramedContent {
            group_id: self.group_id.clone(),
            epoch: self.epoch,
            sender: Sender::Member(self.own_leaf),
            authenticated_data: vec![],
            content: Content::Commit(commit),
        };
        let old_context = self.group_context();
        let mut tbs = Vec::new();
        content.write_tbs(&mut tbs, Some(&old_context));
        let signature = sign_with_label(
            &self.signature_secret,
            "FramedContentTBS",
            &tbs,
        )?;
        // 💡 transcript hashと鍵スケジュール
        let mut confirmed_input = Vec::new();
        confirmed_input
            .extend_from_slice(&WIRE_PUBLIC.to_be_bytes());
        content.write(&mut confirmed_input);
        mls_write_vec(&mut confirmed_input, &signature);
        let mut confirmed_hash_input =
            self.interim_transcript_hash.clone();
        confirmed_hash_input.extend_from_slice(&confirmed_input);
        let new_confirmed = sha256(&confirmed_hash_input).to_vec();
        let new_context = GroupContext {
            confirmed_transcript_hash: new_confirmed.clone(),
            ..provisional.clone()
        };
        let commit_secret = match path_secrets.last() {
            Some(last) => derive_secret(last, "path")?,
            None => random_bytes(32)?,
        };
        let (joiner_secret, welcome_secret, new_secrets) =
            secrets_from_commit(
                &self.secrets.init_secret,
                &commit_secret,
                &new_context,
            )?;
        let confirmation_tag = hmac_sha256(
            &new_secrets.confirmation_key,
            &new_confirmed,
        )
        .to_vec();
        let mut authenticated = AuthenticatedContent {
            content,
            signature,
            confirmation_tag: Some(confirmation_tag.clone()),
            membership_tag: None,
        };
        authenticated.membership_tag = Some(
            authenticated.compute_membership_tag(
                &self.secrets.membership_key,
                &old_context,
            ),
        );
        let commit_message = authenticated.encode_mls_message();

        // 💡 Welcome（追加がある場合）
        let welcome = if added.is_empty() {
            None
        } else {
            let mut group_info = GroupInfo {
                group_context: new_context.clone(),
                extensions: vec![new_tree.encode_extension()],
                confirmation_tag: confirmation_tag.clone(),
                signer: self.own_leaf,
                signature: vec![],
            };
            group_info.sign(&self.signature_secret)?;
            let welcome_key = expand_with_label(
                &welcome_secret,
                "key",
                &[],
                16,
            )?;
            let welcome_nonce = expand_with_label(
                &welcome_secret,
                "nonce",
                &[],
                12,
            )?;
            let encrypted_group_info = aes128_gcm_seal(
                &welcome_key,
                &welcome_nonce,
                &[],
                &group_info.encode(),
            )?;
            let mut secrets = Vec::new();
            for (leaf_index, key_package) in &added {
                let ancestor = lowest_common_ancestor(
                    self.own_leaf,
                    *leaf_index,
                    new_tree.leaf_count(),
                );
                let path_secret = filtered
                    .iter()
                    .position(|node| *node == ancestor)
                    .map(|index| path_secrets[index].clone());
                let group_secrets = encode_group_secrets(
                    &joiner_secret,
                    path_secret.as_deref(),
                );
                let (kem_output, ciphertext) =
                    encrypt_with_label(
                        &key_package.init_key,
                        "Welcome",
                        &encrypted_group_info,
                        &group_secrets,
                    )?;
                secrets.push((
                    key_package.reference(),
                    kem_output,
                    ciphertext,
                ));
            }
            Some(
                Welcome {
                    secrets,
                    encrypted_group_info,
                }
                .encode(),
            )
        };

        let pending_group = MlsGroup {
            group_id: self.group_id.clone(),
            epoch: self.epoch + 1,
            tree: new_tree,
            own_leaf: self.own_leaf,
            own_user_id: self.own_user_id,
            signature_secret: self.signature_secret.clone(),
            external_sender: self.external_sender.clone(),
            confirmed_transcript_hash: new_confirmed.clone(),
            interim_transcript_hash: interim_hash(
                &new_confirmed,
                &confirmation_tag,
            ),
            secrets: new_secrets,
            proposals: vec![],
        };
        Ok(CreatedCommit {
            commit_message,
            welcome,
            pending_group,
            added_user_ids,
            removed_user_ids,
        })
    }

    // 💡 Commitを処理してepochを進める
    pub(crate) fn process_commit(
        &mut self,
        message: &[u8],
    ) -> Result<CommitOutcome, String> {
        let authenticated =
            AuthenticatedContent::decode_mls_message(message)?;
        if authenticated.content.group_id != self.group_id {
            return Err("Commitのgroup_idが一致しません。".to_string());
        }
        if authenticated.content.epoch != self.epoch {
            return Err(format!(
                "Commitのepoch {} が現在のepoch {} と一致しません。",
                authenticated.content.epoch, self.epoch
            ));
        }
        if !authenticated
            .content
            .authenticated_data
            .is_empty()
        {
            return Err(
                "Commitのauthenticated_dataは空にしてください。"
                    .to_string(),
            );
        }
        let committer_leaf = match authenticated.content.sender {
            Sender::Member(leaf) => leaf,
            _ => {
                return Err(
                    "DAVEのCommitはメンバーからだけ受け付けます。"
                        .to_string(),
                )
            }
        };
        let committer_old = self
            .tree
            .leaf(committer_leaf)
            .ok_or_else(|| {
                "Commit送信者の葉が存在しません。".to_string()
            })?
            .clone();
        let old_context = self.group_context();
        authenticated.verify_signature(
            &committer_old.signature_key,
            Some(&old_context),
        )?;
        let expected_membership = authenticated
            .compute_membership_tag(
                &self.secrets.membership_key,
                &old_context,
            );
        match &authenticated.membership_tag {
            Some(tag)
                if hmac_verify(
                    &self.secrets.membership_key,
                    &{
                        let mut tbm = Vec::new();
                        authenticated
                            .content
                            .write_tbs(&mut tbm, Some(&old_context));
                        authenticated.write_auth(&mut tbm);
                        tbm
                    },
                    tag,
                ) && *tag == expected_membership => {}
            _ => {
                return Err(
                    "Commitのmembership_tagが一致しません。"
                        .to_string(),
                )
            }
        }
        let commit = match &authenticated.content.content {
            Content::Commit(commit) => commit.clone(),
            _ => {
                return Err(
                    "Commitメッセージに提案が入っています。"
                        .to_string(),
                )
            }
        };
        // 💡 DAVEでは提案は参照のみ・全提案がキャッシュ済み
        let mut proposals = Vec::new();
        for proposal_or_ref in &commit.proposals {
            match proposal_or_ref {
                ProposalOrRef::Reference(reference) => {
                    let cached = self
                        .proposals
                        .iter()
                        .find(|cached| {
                            &cached.reference == reference
                        })
                        .ok_or_else(|| {
                            "Commitが参照する提案がキャッシュにありません。"
                                .to_string()
                        })?;
                    proposals.push(cached.proposal.clone());
                }
                ProposalOrRef::Proposal(_) => {
                    return Err(
                        "DAVEのCommitでは提案は参照形式にしてください。"
                            .to_string(),
                    )
                }
            }
        }
        if proposals.iter().any(|proposal| {
            matches!(proposal, Proposal::Remove(leaf) if *leaf == committer_leaf)
        }) {
            return Err(
                "Commit送信者自身をRemoveするCommitは受け付けません。"
                    .to_string(),
            );
        }
        let own_removed = proposals.iter().any(|proposal| {
            matches!(proposal, Proposal::Remove(leaf) if *leaf == self.own_leaf)
        });
        let mut new_tree = self.tree.clone();
        let (added, removed_user_ids) =
            self.apply_proposals(&mut new_tree, &proposals)?;
        let added_leaves: Vec<u32> =
            added.iter().map(|(leaf, _)| *leaf).collect();
        let added_user_ids: Vec<u64> = added
            .iter()
            .map(|(_, kp)| kp.leaf_node.user_id())
            .collect();
        if own_removed {
            return Ok(CommitOutcome {
                added_user_ids,
                removed_user_ids,
                own_removed: true,
            });
        }
        let path_required = proposals.is_empty()
            || proposals
                .iter()
                .any(|p| matches!(p, Proposal::Remove(_)));
        let commit_secret = match &commit.path {
            None => {
                if path_required {
                    return Err(
                        "このCommitにはUpdatePathが必要です。"
                            .to_string(),
                    );
                }
                vec![0u8; 32]
            }
            Some(path) => self.apply_update_path(
                &mut new_tree,
                committer_leaf,
                &committer_old,
                path,
                &added_leaves,
            )?,
        };
        // 💡 transcript hashと鍵スケジュール
        let mut confirmed_input = Vec::new();
        confirmed_input
            .extend_from_slice(&WIRE_PUBLIC.to_be_bytes());
        authenticated.content.write(&mut confirmed_input);
        mls_write_vec(&mut confirmed_input, &authenticated.signature);
        let mut confirmed_hash_input =
            self.interim_transcript_hash.clone();
        confirmed_hash_input.extend_from_slice(&confirmed_input);
        let new_confirmed = sha256(&confirmed_hash_input).to_vec();
        let new_context = GroupContext {
            group_id: self.group_id.clone(),
            epoch: self.epoch + 1,
            tree_hash: new_tree.root_hash(),
            confirmed_transcript_hash: new_confirmed.clone(),
            extensions: vec![self.external_sender.to_extension()],
        };
        let (_, _, new_secrets) = secrets_from_commit(
            &self.secrets.init_secret,
            &commit_secret,
            &new_context,
        )?;
        let expected_tag = hmac_sha256(
            &new_secrets.confirmation_key,
            &new_confirmed,
        )
        .to_vec();
        if authenticated.confirmation_tag.as_deref()
            != Some(expected_tag.as_slice())
        {
            return Err(
                "Commitのconfirmation_tagが一致しません。"
                    .to_string(),
            );
        }
        self.epoch += 1;
        self.tree = new_tree;
        self.confirmed_transcript_hash = new_confirmed.clone();
        self.interim_transcript_hash =
            interim_hash(&new_confirmed, &expected_tag);
        self.secrets = new_secrets;
        self.proposals.clear();
        Ok(CommitOutcome {
            added_user_ids,
            removed_user_ids,
            own_removed: false,
        })
    }

    // 💡 UpdatePathを合流し、commit_secretを返す
    fn apply_update_path(
        &self,
        new_tree: &mut RatchetTree,
        committer_leaf: u32,
        committer_old: &LeafNode,
        path: &UpdatePath,
        added_leaves: &[u32],
    ) -> Result<Vec<u8>, String> {
        let new_leaf = &path.leaf_node;
        if new_leaf.source != 3 {
            return Err(
                "UpdatePathのLeafNode sourceはcommitにしてください。"
                    .to_string(),
            );
        }
        if new_leaf.identity != committer_old.identity
            || new_leaf.signature_key != committer_old.signature_key
        {
            return Err(
                "Commitで送信者のcredential・signature_keyは変更できません。"
                    .to_string(),
            );
        }
        if new_leaf.encryption_key == committer_old.encryption_key {
            return Err(
                "UpdatePathのLeafNode encryption_keyは新しい鍵にしてください。"
                    .to_string(),
            );
        }
        new_leaf.validate(Some((&self.group_id, committer_leaf)))?;
        let filtered =
            new_tree.filtered_direct_path(committer_leaf);
        if path.nodes.len() != filtered.len() {
            return Err(format!(
                "UpdatePathのノード数{}がフィルタ済み直接経路{}と一致しません。",
                path.nodes.len(),
                filtered.len()
            ));
        }
        // 💡 公開鍵の重複確認
        let mut existing_keys: Vec<Vec<u8>> = new_tree
            .nodes
            .iter()
            .filter_map(|node| {
                node.as_ref()
                    .map(|node| node.encryption_key().to_vec())
            })
            .collect();
        existing_keys.retain(|key| {
            key != &committer_old.encryption_key
        });
        for node in &path.nodes {
            p256_validate_public_key(&node.encryption_key)?;
            if existing_keys.contains(&node.encryption_key)
                || node.encryption_key == new_leaf.encryption_key
            {
                return Err(
                    "UpdatePathの公開鍵が木の中で重複しています。"
                        .to_string(),
                );
            }
            existing_keys.push(node.encryption_key.clone());
        }
        // 💡 暗号化先の数を確認してから合流する
        let direct =
            direct_path(committer_leaf, new_tree.leaf_count());
        let mut resolutions: Vec<Vec<usize>> = Vec::new();
        {
            let mut child_node = committer_leaf as usize * 2;
            let mut filtered_iter = filtered.iter();
            let mut current = filtered_iter.next();
            for parent in &direct {
                let copath = if child_node < *parent {
                    tree_right(*parent)
                } else {
                    tree_left(*parent)
                };
                if current == Some(parent) {
                    resolutions.push(
                        new_tree.resolution(copath, added_leaves),
                    );
                    current = filtered_iter.next();
                }
                child_node = *parent;
            }
        }
        for (index, resolution) in resolutions.iter().enumerate() {
            if path.nodes[index].encrypted_path_secrets.len()
                != resolution.len()
            {
                return Err(
                    "UpdatePathの暗号化path secretの数がresolutionと一致しません。"
                        .to_string(),
                );
            }
        }
        // 💡 合流
        for parent in &direct {
            new_tree.nodes[*parent] = None;
            new_tree.private_keys.remove(parent);
        }
        for (index, parent) in filtered.iter().enumerate() {
            new_tree.nodes[*parent] = Some(Node::Parent(ParentNode {
                encryption_key: path.nodes[index]
                    .encryption_key
                    .clone(),
                parent_hash: vec![],
                unmerged_leaves: vec![],
            }));
        }
        new_tree.nodes[committer_leaf as usize * 2] =
            Some(Node::Leaf(new_leaf.clone()));
        if committer_leaf != self.own_leaf {
            new_tree
                .private_keys
                .remove(&(committer_leaf as usize * 2));
        }
        // 💡 親ハッシュを上から埋めて葉と照合する
        let mut above_hash: Vec<u8> = Vec::new();
        for parent in filtered.iter().rev() {
            if let Some(Some(Node::Parent(node))) =
                new_tree.nodes.get_mut(*parent)
            {
                node.parent_hash = above_hash.clone();
            }
            above_hash = new_tree
                .parent_hash_value(*parent, committer_leaf)
                .ok_or_else(|| {
                    "親ハッシュを計算できませんでした。".to_string()
                })?;
        }
        if new_leaf.parent_hash.as_deref() != Some(above_hash.as_slice())
        {
            return Err(
                "UpdatePathのLeafNode parent_hashが一致しません。"
                    .to_string(),
            );
        }
        // 💡 path secretを復号する
        let provisional = GroupContext {
            group_id: self.group_id.clone(),
            epoch: self.epoch + 1,
            tree_hash: new_tree.root_hash(),
            confirmed_transcript_hash: self
                .confirmed_transcript_hash
                .clone(),
            extensions: vec![self.external_sender.to_extension()],
        };
        let provisional_bytes = provisional.encode();
        if filtered.is_empty() {
            return Err(
                "UpdatePathにノードがなくcommit_secretを導けません。"
                    .to_string(),
            );
        }
        let mut decrypted: Option<(usize, Vec<u8>)> = None;
        for (index, resolution) in resolutions.iter().enumerate() {
            for (position, target) in resolution.iter().enumerate() {
                if let Some(private) =
                    self.tree.private_keys.get(target)
                {
                    let (kem_output, ciphertext) = &path.nodes
                        [index]
                        .encrypted_path_secrets[position];
                    if let Ok(secret) = decrypt_with_label(
                        private,
                        "UpdatePathNode",
                        &provisional_bytes,
                        kem_output,
                        ciphertext,
                    ) {
                        decrypted = Some((index, secret));
                        break;
                    }
                }
            }
            if decrypted.is_some() {
                break;
            }
        }
        let (start_index, mut path_secret) =
            decrypted.ok_or_else(|| {
                "UpdatePathのpath secretを復号できませんでした。"
                    .to_string()
            })?;
        // 💡 上位へ導いて公開鍵と照合し、秘密鍵を保存する
        for index in start_index..filtered.len() {
            if index > start_index {
                path_secret = derive_secret(&path_secret, "path")?;
            }
            let node_secret = derive_secret(&path_secret, "node")?;
            let (private, public) =
                hpke_derive_key_pair(&node_secret)?;
            if public != path.nodes[index].encryption_key {
                return Err(
                    "UpdatePathの公開鍵がpath secretから導いた鍵と一致しません。"
                        .to_string(),
                );
            }
            new_tree
                .private_keys
                .insert(filtered[index], private);
        }
        derive_secret(&path_secret, "path")
    }
}

// 📌 Welcome受信処理
impl MlsGroup {
    // 💡 Welcomeからグループへ参加する
    // 💡 GroupInfo暗号化のAADは空として扱う（実相互運用で要確認）
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn process_welcome(
        group_id: &[u8],
        own_user_id: u64,
        signature_secret: Vec<u8>,
        external_sender: ExternalSender,
        key_package: &KeyPackage,
        init_secret: &[u8],
        leaf_secret: &[u8],
        welcome_bytes: &[u8],
    ) -> Result<MlsGroup, String> {
        key_package.validate()?;
        if key_package.leaf_node.user_id() != own_user_id {
            return Err(
                "Welcome用KeyPackageのユーザーIDが一致しません。"
                    .to_string(),
            );
        }
        if p256_public_key(init_secret)? != key_package.init_key
            || p256_public_key(leaf_secret)?
                != key_package.leaf_node.encryption_key
            || p256_public_key(&signature_secret)?
                != key_package.leaf_node.signature_key
        {
            return Err(
                "Welcome用KeyPackageと秘密鍵が対応していません。"
                    .to_string(),
            );
        }
        let welcome = Welcome::decode(welcome_bytes)?;
        let reference = key_package.reference();
        let mut matched = welcome
            .secrets
            .iter()
            .filter(|(candidate, _, _)| *candidate == reference);
        let (_, kem_output, ciphertext) =
            matched.next().ok_or_else(|| {
                "Welcomeに自分のKeyPackage向けGroupSecretsがありません。"
                    .to_string()
            })?;
        if matched.next().is_some() {
            return Err(
                "Welcomeに自分のKeyPackage向けGroupSecretsが複数あります。"
                    .to_string(),
            );
        }
        let group_secrets = decrypt_with_label(
            init_secret,
            "Welcome",
            &welcome.encrypted_group_info,
            kem_output,
            ciphertext,
        )?;
        let (joiner_secret, path_secret) =
            decode_group_secrets(&group_secrets)?;
        if joiner_secret.len() != 32 {
            return Err(
                "Welcomeのjoiner_secretは32バイトにしてください。"
                    .to_string(),
            );
        }
        if let Some(secret) = &path_secret {
            if secret.len() != 32 {
                return Err(
                    "Welcomeのpath_secretは32バイトにしてください。"
                        .to_string(),
                );
            }
        }
        // 💡 GroupContext取得前にwelcome_secretだけ先に導く
        let member_secret =
            hkdf_extract(&joiner_secret, &[0u8; 32]);
        let welcome_secret =
            derive_secret(&member_secret, "welcome")?;
        let welcome_key =
            expand_with_label(&welcome_secret, "key", &[], 16)?;
        let welcome_nonce =
            expand_with_label(&welcome_secret, "nonce", &[], 12)?;
        let group_info_bytes = aes128_gcm_open(
            &welcome_key,
            &welcome_nonce,
            &[],
            &welcome.encrypted_group_info,
        )?;
        let group_info = GroupInfo::decode(&group_info_bytes)?;
        let context = &group_info.group_context;
        if context.group_id != group_id {
            return Err(
                "Welcomeのgroup_idが一致しません。".to_string(),
            );
        }
        if context.epoch == 0 {
            return Err(
                "Welcomeのepochは1以上にしてください。".to_string(),
            );
        }
        if context.external_senders()? != vec![external_sender.clone()]
        {
            return Err(
                "Welcomeのexternal_sendersが期待する音声ゲートウェイと一致しません。"
                    .to_string(),
            );
        }
        if group_info.extensions.len() != 1
            || group_info.extensions[0].extension_type
                != EXT_RATCHET_TREE
        {
            return Err(
                "DAVEのWelcomeにはratchet_tree拡張が1件必要です。"
                    .to_string(),
            );
        }
        let mut tree = RatchetTree::decode_extension(
            &group_info.extensions[0].data,
        )?;
        tree.validate(group_id)?;
        if tree.root_hash() != context.tree_hash {
            return Err(
                "Welcomeのtree_hashがラチェット木と一致しません。"
                    .to_string(),
            );
        }
        let signer_leaf = tree
            .leaf(group_info.signer)
            .ok_or_else(|| {
                "Welcomeのsigner葉が存在しません。".to_string()
            })?
            .clone();
        group_info.verify(&signer_leaf.signature_key)?;
        // 💡 自分の葉をちょうど1件特定する
        let mut own_matches = Vec::new();
        for leaf_index in 0..tree.leaf_count() {
            if let Some(leaf) = tree.leaf(leaf_index as u32) {
                if leaf.identity == key_package.leaf_node.identity
                    && leaf.encryption_key
                        == key_package.leaf_node.encryption_key
                    && leaf.signature_key
                        == key_package.leaf_node.signature_key
                {
                    own_matches.push(leaf_index as u32);
                }
            }
        }
        if own_matches.len() != 1 {
            return Err(
                "Welcomeのラチェット木で自分の葉をちょうど1件特定できませんでした。"
                    .to_string(),
            );
        }
        let own_leaf = own_matches[0];
        if group_info.signer == own_leaf {
            return Err(
                "Welcomeのsignerが自分自身になっています。"
                    .to_string(),
            );
        }
        let (derived_welcome_secret, secrets) =
            secrets_from_joiner(&joiner_secret, context)?;
        if derived_welcome_secret != welcome_secret {
            return Err(
                "Welcomeのwelcome_secret導出が一致しません。"
                    .to_string(),
            );
        }
        let expected_tag = hmac_sha256(
            &secrets.confirmation_key,
            &context.confirmed_transcript_hash,
        )
        .to_vec();
        if group_info.confirmation_tag != expected_tag {
            return Err(
                "Welcomeのconfirmation_tagが一致しません。"
                    .to_string(),
            );
        }
        tree.private_keys
            .insert(own_leaf as usize * 2, leaf_secret.to_vec());
        // 💡 path_secretから祖先ノードの秘密鍵を導く
        if let Some(mut secret) = path_secret {
            let ancestor = lowest_common_ancestor(
                group_info.signer,
                own_leaf,
                tree.leaf_count(),
            );
            let direct = direct_path(own_leaf, tree.leaf_count());
            let start = direct
                .iter()
                .position(|node| *node == ancestor)
                .ok_or_else(|| {
                    "Welcomeのpath_secretに対応する祖先が直接経路にありません。"
                        .to_string()
                })?;
            for parent in &direct[start..] {
                let parent_key = match tree.nodes.get(*parent) {
                    Some(Some(Node::Parent(node))) => {
                        node.encryption_key.clone()
                    }
                    _ => {
                        return Err(
                            "Welcomeのpath_secretに対応する親ノードが空白です。"
                                .to_string(),
                        )
                    }
                };
let node_secret = derive_secret(&secret, "node")?;
                let (private, public) =
                    hpke_derive_key_pair(&node_secret)?;
                if public != parent_key {
                    return Err(
                        "Welcomeのpath_secretから導いた公開鍵が親ノードと一致しません。"
                            .to_string(),
                    );
                }
                tree.private_keys.insert(*parent, private);
                secret = derive_secret(&secret, "path")?;
            }
        }
        Ok(MlsGroup {
            group_id: group_id.to_vec(),
            epoch: context.epoch,
            tree,
            own_leaf,
            own_user_id,
            signature_secret,
            external_sender,
            confirmed_transcript_hash: context
                .confirmed_transcript_hash
                .clone(),
            interim_transcript_hash: interim_hash(
                &context.confirmed_transcript_hash,
                &group_info.confirmation_tag,
            ),
            secrets,
            proposals: vec![],
        })
    }
}

// 💡 テスト用に外部送信者の提案を作る
#[cfg(test)]
pub(crate) fn create_external_proposal_for_test(
    group_id: &[u8],
    epoch: u64,
    proposal: Proposal,
    external_secret: &[u8],
) -> Result<Vec<u8>, String> {
    let content = FramedContent {
        group_id: group_id.to_vec(),
        epoch,
        sender: Sender::External(0),
        authenticated_data: vec![],
        content: Content::Proposal(proposal),
    };
    let mut tbs = Vec::new();
    content.write_tbs(&mut tbs, None);
    let signature =
        sign_with_label(external_secret, "FramedContentTBS", &tbs)?;
    Ok(AuthenticatedContent {
        content,
        signature,
        confirmation_tag: None,
        membership_tag: None,
    }
    .encode_mls_message())
}

#[cfg(test)]
mod tests {
    use super::*;

    // 💡 テスト用外部送信者
    fn external_sender() -> (Vec<u8>, ExternalSender) {
        let secret = p256_random_secret().unwrap();
        let sender = ExternalSender {
            signature_key: p256_public_key(&secret).unwrap(),
            identity: 0u64.to_be_bytes().to_vec(),
        };
        (secret, sender)
    }

    // 💡 テスト用メンバー情報
    struct Member {
        user_id: u64,
        signature_secret: Vec<u8>,
        key_package: KeyPackage,
        init_secret: Vec<u8>,
        leaf_secret: Vec<u8>,
    }

    // 💡 テスト用メンバーを作る
    fn member(user_id: u64) -> Member {
        let signature_secret = p256_random_secret().unwrap();
        let (key_package, init_secret, leaf_secret) =
            create_key_package(user_id, &signature_secret).unwrap();
        Member {
            user_id,
            signature_secret,
            key_package,
            init_secret,
            leaf_secret,
        }
    }

    // 💡 外部Add提案を全グループへ配る
    fn distribute_add(
        groups: &mut [&mut MlsGroup],
        group_id: &[u8],
        epoch: u64,
        joining: &Member,
        external_secret: &[u8],
    ) -> Vec<u8> {
        let message = create_external_proposal_for_test(
            group_id,
            epoch,
            Proposal::Add(joining.key_package.clone()),
            external_secret,
        )
        .unwrap();
        let mut reference = Vec::new();
        for group in groups.iter_mut() {
            reference =
                group.cache_external_proposal(&message).unwrap();
        }
        reference
    }

    // 💡 Welcomeで参加する
    fn join(
        group_id: &[u8],
        joining: &Member,
        external_sender: &ExternalSender,
        welcome: &[u8],
    ) -> MlsGroup {
        MlsGroup::process_welcome(
            group_id,
            joining.user_id,
            joining.signature_secret.clone(),
            external_sender.clone(),
            &joining.key_package,
            &joining.init_secret,
            &joining.leaf_secret,
            welcome,
        )
        .unwrap()
    }

    // 🧪 木の計算
    #[test]
    fn tree_math() {
        assert_eq!(tree_level(0), 0);
        assert_eq!(tree_level(1), 1);
        assert_eq!(tree_level(3), 2);
        assert_eq!(tree_level(7), 3);
        assert_eq!(tree_node_count(4), 7);
        assert_eq!(tree_root(1), 0);
        assert_eq!(tree_root(2), 1);
        assert_eq!(tree_root(4), 3);
        assert_eq!(tree_parent(0), 1);
        assert_eq!(tree_parent(2), 1);
        assert_eq!(tree_parent(4), 5);
        assert_eq!(tree_parent(6), 5);
        assert_eq!(tree_parent(1), 3);
        assert_eq!(tree_parent(5), 3);
        assert_eq!(tree_left(3), 1);
        assert_eq!(tree_right(3), 5);
        assert_eq!(tree_sibling(0), 2);
        assert_eq!(direct_path(0, 4), vec![1, 3]);
        assert_eq!(direct_path(3, 4), vec![5, 3]);
        assert_eq!(lowest_common_ancestor(0, 1, 4), 1);
        assert_eq!(lowest_common_ancestor(0, 3, 4), 3);
    }

    // 🧪 2人から4人までの参加・削除・再参加
    #[test]
    fn mock_group_roundtrip() {
        let group_id = 123456789u64.to_be_bytes().to_vec();
        let (external_secret, external) = external_sender();
        let alice = member(1001);
        let bob = member(1002);
        let carol = member(1003);
        let dave = member(1004);
        let mut group_a = MlsGroup::create(
            group_id.clone(),
            alice.user_id,
            alice.signature_secret.clone(),
            external.clone(),
        )
        .unwrap();

        // 💡 AliceがBobを追加する
        let reference = distribute_add(
            &mut [&mut group_a],
            &group_id,
            0,
            &bob,
            &external_secret,
        );
        let created =
            group_a.create_commit(&[reference]).unwrap();
        let mut group_b = join(
            &group_id,
            &bob,
            &external,
            created.welcome.as_ref().unwrap(),
        );
        group_a = created.pending_group;
        assert_eq!(group_a.epoch, 1);
        assert_eq!(group_b.epoch, 1);
        assert_eq!(group_a.members(), group_b.members());
        assert_eq!(
            group_a.epoch_authenticator(),
            group_b.epoch_authenticator()
        );
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_b
                .export_secret("test", b"context", 32)
                .unwrap()
        );

        // 💡 BobがCarolを追加し、AliceはCommitを処理する
        let reference = distribute_add(
            &mut [&mut group_a, &mut group_b],
            &group_id,
            1,
            &carol,
            &external_secret,
        );
        let created =
            group_b.create_commit(&[reference]).unwrap();
        let outcome =
            group_a.process_commit(&created.commit_message).unwrap();
        assert_eq!(outcome.added_user_ids, vec![carol.user_id]);
        let mut group_c = join(
            &group_id,
            &carol,
            &external,
            created.welcome.as_ref().unwrap(),
        );
        group_b = created.pending_group;
        assert_eq!(group_a.epoch, 2);
        assert_eq!(group_a.members().len(), 3);
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_c
                .export_secret("test", b"context", 32)
                .unwrap()
        );

        // 💡 AliceがDaveを追加する（4人・木の拡張）
        let reference = distribute_add(
            &mut [&mut group_a, &mut group_b, &mut group_c],
            &group_id,
            2,
            &dave,
            &external_secret,
        );
        let created =
            group_a.create_commit(&[reference]).unwrap();
        group_b
            .process_commit(&created.commit_message)
            .unwrap();
        group_c
            .process_commit(&created.commit_message)
            .unwrap();
        let group_d = join(
            &group_id,
            &dave,
            &external,
            created.welcome.as_ref().unwrap(),
        );
        group_a = created.pending_group;
        assert_eq!(group_a.epoch, 3);
        assert_eq!(group_a.members().len(), 4);
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_d
                .export_secret("test", b"context", 32)
                .unwrap()
        );

        // 💡 CarolをRemoveする
        let carol_leaf = group_a
            .members()
            .into_iter()
            .find(|(_, user_id)| *user_id == carol.user_id)
            .unwrap()
            .0;
        let message = create_external_proposal_for_test(
            &group_id,
            3,
            Proposal::Remove(carol_leaf),
            &external_secret,
        )
        .unwrap();
        let reference_a =
            group_a.cache_external_proposal(&message).unwrap();
        let reference_b =
            group_b.cache_external_proposal(&message).unwrap();
        let reference_c =
            group_c.cache_external_proposal(&message).unwrap();
        assert_eq!(reference_a, reference_b);
        assert_eq!(reference_a, reference_c);
        let created =
            group_a.create_commit(&[reference_a]).unwrap();
        assert!(created.welcome.is_none());
        let outcome_b =
            group_b.process_commit(&created.commit_message).unwrap();
        assert_eq!(outcome_b.removed_user_ids, vec![carol.user_id]);
        let outcome_c =
            group_c.process_commit(&created.commit_message).unwrap();
        assert!(outcome_c.own_removed);
        group_a = created.pending_group;
        assert_eq!(group_a.epoch, 4);
        assert_eq!(group_a.members().len(), 3);
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_b
                .export_secret("test", b"context", 32)
                .unwrap()
        );

        // 💡 Carolが新しいKeyPackageで再参加する
        let carol2 = member(carol.user_id);
        let reference = distribute_add(
            &mut [&mut group_a, &mut group_b],
            &group_id,
            4,
            &carol2,
            &external_secret,
        );
        let created =
            group_b.create_commit(&[reference]).unwrap();
        group_a
            .process_commit(&created.commit_message)
            .unwrap();
        let group_c2 = join(
            &group_id,
            &carol2,
            &external,
            created.welcome.as_ref().unwrap(),
        );
        group_b = created.pending_group;
        assert_eq!(group_b.epoch, 5);
        assert_eq!(group_a.epoch, 5);
        assert_eq!(group_a.members().len(), 4);
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_c2
                .export_secret("test", b"context", 32)
                .unwrap()
        );
    }

    // 🧪 競合したCommitでは勝者側だけが進む
    #[test]
    fn competing_commit() {
        let group_id = 987654321u64.to_be_bytes().to_vec();
        let (external_secret, external) = external_sender();
        let alice = member(2001);
        let bob = member(2002);
        let carol = member(2003);
        let mut group_a = MlsGroup::create(
            group_id.clone(),
            alice.user_id,
            alice.signature_secret.clone(),
            external.clone(),
        )
        .unwrap();
        let reference = distribute_add(
            &mut [&mut group_a],
            &group_id,
            0,
            &bob,
            &external_secret,
        );
        let created =
            group_a.create_commit(&[reference]).unwrap();
        let mut group_b = join(
            &group_id,
            &bob,
            &external,
            created.welcome.as_ref().unwrap(),
        );
        group_a = created.pending_group;

        let reference = distribute_add(
            &mut [&mut group_a, &mut group_b],
            &group_id,
            1,
            &carol,
            &external_secret,
        );
        let created_a =
            group_a.create_commit(std::slice::from_ref(&reference)).unwrap();
        let created_b =
            group_b.create_commit(&[reference]).unwrap();
        // 💡 BobのCommitが勝ち、Aliceは自分のpendingを捨てる
        group_a
            .process_commit(&created_b.commit_message)
            .unwrap();
        let group_c = join(
            &group_id,
            &carol,
            &external,
            created_b.welcome.as_ref().unwrap(),
        );
        group_b = created_b.pending_group;
        assert_eq!(group_a.epoch, 2);
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_b
                .export_secret("test", b"context", 32)
                .unwrap()
        );
        assert_eq!(
            group_a
                .export_secret("test", b"context", 32)
                .unwrap(),
            group_c
                .export_secret("test", b"context", 32)
                .unwrap()
        );
        drop(created_a);
    }
}
