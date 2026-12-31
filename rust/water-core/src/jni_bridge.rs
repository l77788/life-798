//! JNI exports consumed by `com.water.widget.RustCore`.

use crate::oct;
use crate::protocol;
use crate::signer;
use jni::objects::{JObject, JString};
use jni::sys::{jlong, jstring};
use jni::JNIEnv;
use std::ptr;

fn read_string(env: &mut JNIEnv, value: &JString) -> Option<String> {
    env.get_string(value).ok().map(Into::into)
}

fn to_jstring(env: &mut JNIEnv, value: String) -> jstring {
    match env.new_string(value) {
        Ok(s) => s.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeOctSign(
    mut env: JNIEnv,
    _this: JObject,
    payload: JString,
    key_source: JString,
    endpoint: JString,
    bucket_seconds: jlong,
) -> jstring {
    let (Some(payload), Some(key_source), Some(endpoint)) = (
        read_string(&mut env, &payload),
        read_string(&mut env, &key_source),
        read_string(&mut env, &endpoint),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, oct::oct_sign(&payload, &key_source, &endpoint, bucket_seconds))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeProtocolLogin(
    mut env: JNIEnv,
    _this: JObject,
    phone: JString,
    sms_code: JString,
    time_ms: jlong,
) -> jstring {
    let (Some(phone), Some(sms_code)) = (
        read_string(&mut env, &phone),
        read_string(&mut env, &sms_code),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, protocol::login(&phone, &sms_code, time_ms))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeProtocolDevice(
    mut env: JNIEnv,
    _this: JObject,
    query_json: JString,
    token: JString,
    uid: JString,
    endpoint: JString,
    server_time_ms: jlong,
) -> jstring {
    let (Some(query_json), Some(token), Some(uid), Some(endpoint)) = (
        read_string(&mut env, &query_json),
        read_string(&mut env, &token),
        read_string(&mut env, &uid),
        read_string(&mut env, &endpoint),
    ) else {
        return ptr::null_mut();
    };
    match protocol::device(&query_json, &token, &uid, &endpoint, server_time_ms) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeProtocolScore(
    mut env: JNIEnv,
    _this: JObject,
    ad_id: JString,
    token: JString,
    uid: JString,
    server_time_ms: jlong,
) -> jstring {
    let (Some(ad_id), Some(token), Some(uid)) = (
        read_string(&mut env, &ad_id),
        read_string(&mut env, &token),
        read_string(&mut env, &uid),
    ) else {
        return ptr::null_mut();
    };
    match protocol::score(&ad_id, &token, &uid, server_time_ms) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeSignerSignAt(
    mut env: JNIEnv,
    _this: JObject,
    ad_id: JString,
    token: JString,
    uid: JString,
    salt: JString,
    now_millis: jlong,
) -> jstring {
    let (Some(ad_id), Some(token), Some(uid), Some(salt)) = (
        read_string(&mut env, &ad_id),
        read_string(&mut env, &token),
        read_string(&mut env, &uid),
        read_string(&mut env, &salt),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, signer::sign_at(&ad_id, &token, &uid, &salt, now_millis))
}

