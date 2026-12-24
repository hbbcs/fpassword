//! 加密原语：Argon2id 密钥派生与 AES-256-GCM 认证加密
use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;
use zeroize::Zeroizing;

/// AES-256 密钥长度
pub const KEY_LEN: usize = 32;
/// GCM nonce 长度
pub const NONCE_LEN: usize = 12;
/// GCM 认证标签长度
pub const TAG_LEN: usize = 16;

/// KDF 参数（写入文件头部）
#[derive(Clone, Copy, Debug)]
pub struct KdfParams {
    pub mem_kb: u32,
    pub time_cost: u32,
    pub lanes: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        // 64MB 内存、t=3、单通道
        Self { mem_kb: 64 * 1024, time_cost: 3, lanes: 1 }
    }
}

/// 生成 N 字节随机数
pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    OsRng.fill_bytes(&mut buf);
    buf
}

/// 使用 Argon2id 从主密码派生 32 字节密钥
pub fn derive_key(password: &str, salt: &[u8], params: KdfParams) -> Zeroizing<[u8; KEY_LEN]> {
    let p = Params::new(params.mem_kb, params.time_cost, params.lanes, Some(KEY_LEN))
        .expect("无效的 Argon2 参数");
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, p);
    let mut key = Zeroizing::new([0u8; KEY_LEN]);
    argon
        .hash_password_into(password.as_bytes(), salt, key.as_mut())
        .expect("密钥派生失败");
    key
}

/// AES-256-GCM 加密：返回 nonce + 密文(含 tag)
pub fn encrypt(key: &[u8; KEY_LEN], plaintext: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new_from_slice(key).expect("密钥长度错误");
    let nonce_bytes = random_bytes::<NONCE_LEN>();
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher.encrypt(nonce, plaintext).expect("加密失败");
    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    out
}

/// 解密：失败（篡改或密钥错）返回 None
pub fn decrypt(key: &[u8; KEY_LEN], data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < NONCE_LEN + TAG_LEN {
        return None;
    }
    let (nonce_bytes, ciphertext) = data.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher.decrypt(nonce, ciphertext).ok()
}