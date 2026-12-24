//! 单文件密码库：读写、增删改查、加密存储
use std::fs;
use std::path::PathBuf;
use zeroize::Zeroize;

use crate::crypto::{self, KdfParams, KEY_LEN};
use crate::model::{Entry, Group, Record};

const MAGIC: &[u8; 8] = b"PWMGR001";
const VERSION: u32 = 1;
const SALT_LEN: usize = 32;
const VERIFY_PLAIN: &[u8] = b"PWMGR-VERIFY";
/// 校验块长度：nonce + 明文长度 + tag（12 + 12 + 16 = 40）
const VERIFIER_LEN: usize = crypto::NONCE_LEN + VERIFY_PLAIN.len() + crypto::TAG_LEN;

/// 内存中的密码库
pub struct Vault {
    pub path: PathBuf,
    pub kdf: KdfParams,
    pub salt: [u8; SALT_LEN],
    key: Option<[u8; KEY_LEN]>,
    pub groups: Vec<Group>,
    pub entries: Vec<Entry>,
}

impl Vault {
    /// 创建新库（尚未写盘）
    pub fn create(path: PathBuf, password: &str) -> Result<Self, String> {
        let salt = crypto::random_bytes::<SALT_LEN>();
        let kdf = KdfParams::default();
        let key = crypto::derive_key(password, &salt, kdf);
        Ok(Vault {
            path,
            kdf,
            salt,
            key: Some(*key),
            groups: Vec::new(),
            entries: Vec::new(),
        })
    }

    /// 打开已有库，验证主密码
    pub fn open(path: PathBuf, password: &str) -> Result<Self, String> {
        let data = fs::read(&path).map_err(|e| format!("读取文件失败: {e}"))?;
        let (kdf, salt, verifier, raw_records) = Self::parse_header(&data)?;
        let key = crypto::derive_key(password, &salt, kdf);
        let plain = crypto::decrypt(&key, &verifier).ok_or("主密码错误")?;
        if plain != VERIFY_PLAIN {
            return Err("主密码错误".into());
        }
        let mut groups = Vec::new();
        let mut entries = Vec::new();
        for raw in raw_records {
            if let Some(p) = crypto::decrypt(&key, &raw) {
                if let Ok(rec) = serde_json::from_slice::<Record>(&p) {
                    match rec {
                        Record::Group(g) => groups.push(g),
                        Record::Entry(e) => entries.push(e),
                    }
                }
            }
        }
        Ok(Vault { path, kdf, salt, key: Some(*key), groups, entries })
    }

    /// 解析文件头，返回 KDF、盐、校验块与原始密文记录
    fn parse_header(
        data: &[u8],
    ) -> Result<(KdfParams, [u8; SALT_LEN], Vec<u8>, Vec<Vec<u8>>), String> {
        let head_len = 24 + SALT_LEN + VERIFIER_LEN + 8;
        if data.len() < head_len {
            return Err("文件过短或已损坏".into());
        }
        if &data[0..8] != MAGIC {
            return Err("不是有效的密码库文件".into());
        }
        let version = u32::from_le_bytes(data[8..12].try_into().unwrap());
        if version != VERSION {
            return Err(format!("不支持的文件版本: {version}"));
        }
        let kdf = KdfParams {
            mem_kb: u32::from_le_bytes(data[12..16].try_into().unwrap()),
            time_cost: u32::from_le_bytes(data[16..20].try_into().unwrap()),
            lanes: u32::from_le_bytes(data[20..24].try_into().unwrap()),
        };
        let salt: [u8; SALT_LEN] = data[24..24 + SALT_LEN].try_into().unwrap();
        let mut pos = 24 + SALT_LEN;
        let verifier = data[pos..pos + VERIFIER_LEN].to_vec();
        pos += VERIFIER_LEN;
        let count = u64::from_le_bytes(data[pos..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        let mut records = Vec::with_capacity(count);
        for _ in 0..count {
            if pos + 4 > data.len() {
                break;
            }
            let len = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if pos + len > data.len() {
                break;
            }
            records.push(data[pos..pos + len].to_vec());
            pos += len;
        }
        Ok((kdf, salt, verifier, records))
    }

    /// 保存整个库（临时文件 + 重命名，实现原子写）
    pub fn save(&self) -> Result<(), String> {
        let key = self.key.as_ref().ok_or("库已锁定")?;
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&self.kdf.mem_kb.to_le_bytes());
        out.extend_from_slice(&self.kdf.time_cost.to_le_bytes());
        out.extend_from_slice(&self.kdf.lanes.to_le_bytes());
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&crypto::encrypt(key, VERIFY_PLAIN));
        let mut records: Vec<Vec<u8>> = Vec::new();
        for g in &self.groups {
            let plain = serde_json::to_vec(&Record::Group(g.clone())).unwrap();
            records.push(crypto::encrypt(key, &plain));
        }
        for e in &self.entries {
            let plain = serde_json::to_vec(&Record::Entry(e.clone())).unwrap();
            records.push(crypto::encrypt(key, &plain));
        }
        out.extend_from_slice(&(records.len() as u64).to_le_bytes());
        for r in &records {
            out.extend_from_slice(&(r.len() as u32).to_le_bytes());
            out.extend_from_slice(r);
        }
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, &out).map_err(|e| format!("写入失败: {e}"))?;
        fs::rename(&tmp, &self.path).map_err(|e| format!("重命名失败: {e}"))?;
        Ok(())
    }

    /// 修改主密码：换新盐、重派生密钥并重加密所有记录
    pub fn change_password(&mut self, new_password: &str) -> Result<(), String> {
        let new_salt = crypto::random_bytes::<SALT_LEN>();
        let new_key = crypto::derive_key(new_password, &new_salt, self.kdf);
        self.salt = new_salt;
        self.key = Some(*new_key);
        self.save()
    }

    /// 锁定：清零密钥与内存中条目密码
    pub fn lock(&mut self) {
        if let Some(mut k) = self.key.take() {
            k.zeroize();
        }
        for e in &mut self.entries {
            e.password.zeroize();
        }
        self.entries.clear();
        self.groups.clear();
    }
}