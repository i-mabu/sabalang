// 📌 DAVE（Discord音声E2EE）コア
// 💡 MLS・フレーム暗号化・セッション状態機械を集約する
// 💡 音声トランスポートへの配線は cli_sidecar_voice.rs が担い、
// 💡 join_voice から実接続する。実Discord検証は未実施

pub(crate) mod crypto;
pub(crate) mod frame;
pub(crate) mod mls;
pub(crate) mod session;
