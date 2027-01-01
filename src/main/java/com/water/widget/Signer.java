package com.water.widget;

/**
 * 旧版小程序积分任务 MD5 签名（30 秒时间桶）。
 *
 * 实现已迁移到 Rust：`rust/water-core/src/signer.rs`。盐值仍由本地
 * secrets.properties 或 CI secrets 注入；salt 为空时返回空字符串。
 */
public class Signer {

    static String sign(String adId, String token, String uid, String salt) {
        return signAt(adId, token, uid, salt, System.currentTimeMillis());
    }

    static String signAt(String adId, String token, String uid, String salt, long now) {
        return RustCore.INSTANCE.signerSignAt(adId, token, uid, salt == null ? "" : salt, now);
    }
}
