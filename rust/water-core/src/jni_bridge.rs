//! JNI exports consumed by `com.water.widget.RustCore`.

use crate::account_planner;
use crate::account;
use crate::app_updates;
use crate::auto_tasks;
use crate::auth_redactor;
use crate::daily_sign_in;
use crate::dashboard_ui;
use crate::device_detail;
use crate::device_id;
use crate::device_status;
use crate::diag_rotation;
use crate::diag_repeat;
use crate::oct;
use crate::mission;
use crate::login_ui;
use crate::protocol;
use crate::ilife_request;
use crate::rate_limiter;
use crate::score_ui;
use crate::signer;
use crate::task_notification;
use crate::task_log;
use crate::task_done;
use crate::task_lease;
use crate::task_run;
use crate::task_ui;
use crate::task_protocol;
use crate::task_pass;
use crate::token_validity;
use crate::token_import;
use crate::usage_ledger;
use crate::use_score;
use crate::water_consumption;
use crate::water_bill_log;
use crate::water_estimate;
use crate::water_service;
use crate::water_control;
use crate::wallet;
use crate::widget_palette;
use crate::widget_text;
use jni::objects::{JByteArray, JLongArray, JObject, JString, JValue};
use jni::sys::{jboolean, jdouble, jint, jlong, jlongArray, jstring};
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

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskMergeMissions(
    mut env: JNIEnv,
    _this: JObject,
    main_json: JString,
    app_json: JString,
) -> jstring {
    let (Some(main_json), Some(app_json)) = (
        read_string(&mut env, &main_json),
        read_string(&mut env, &app_json),
    ) else {
        return ptr::null_mut();
    };
    match mission::merge_missions(&main_json, &app_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskBuildWork(
    mut env: JNIEnv,
    _this: JObject,
    missions_json: JString,
    done_count_json: JString,
    max_items: jint,
) -> jstring {
    let (Some(missions_json), Some(done_count_json)) = (
        read_string(&mut env, &missions_json),
        read_string(&mut env, &done_count_json),
    ) else {
        return ptr::null_mut();
    };
    match mission::build_work(&missions_json, &done_count_json, i64::from(max_items)) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDailySignInPlan(
    mut env: JNIEnv,
    _this: JObject,
    week_mask: jint,
    week_day: jint,
    ad_id: JString,
    score: jint,
    rules_json: JString,
) -> jstring {
    let (Some(ad_id), Some(rules_json)) = (
        read_string(&mut env, &ad_id),
        read_string(&mut env, &rules_json),
    ) else {
        return ptr::null_mut();
    };
    match daily_sign_in::plan(week_mask, week_day, Some(&ad_id), score, &rules_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceDetailParse(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    fallback_id: JString,
) -> jstring {
    let (Some(json_text), Some(fallback_id)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &fallback_id),
    ) else {
        return ptr::null_mut();
    };
    match device_detail::parse(&json_text, &fallback_id) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceDetailErrorMessage(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    err: JString,
) -> jstring {
    let (Some(json_text), Some(err)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &err),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, device_detail::error_message(&json_text, &err))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskMissionBody(
    mut env: JNIEnv,
    _this: JObject,
    ad_id: JString,
    score: jint,
    platform: JString,
) -> jstring {
    let (Some(ad_id), Some(platform)) = (
        read_string(&mut env, &ad_id),
        read_string(&mut env, &platform),
    ) else {
        return ptr::null_mut();
    };
    match task_protocol::mission_body(&ad_id, score, &platform) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskSignInBody(
    mut env: JNIEnv,
    _this: JObject,
    ad_id: JString,
    week_day: jint,
    base_score: jint,
    platform: JString,
) -> jstring {
    let (Some(ad_id), Some(platform)) = (
        read_string(&mut env, &ad_id),
        read_string(&mut env, &platform),
    ) else {
        return ptr::null_mut();
    };
    match task_protocol::sign_in_body(&ad_id, week_day, base_score, &platform) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskIsVersionBlockedFailure(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jboolean {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return 0;
    };
    if task_protocol::is_version_blocked_failure(&json_text) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskShouldSkipRemainingRounds(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jboolean {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return 0;
    };
    if task_protocol::should_skip_remaining_rounds(&json_text) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskFailure(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    error_text: JString,
    has_error: jboolean,
    token: JString,
) -> jstring {
    let (Some(json_text), Some(error_text), Some(token)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &error_text),
        read_string(&mut env, &token),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(
        &mut env,
        task_protocol::failure(&json_text, &error_text, has_error != 0, &token),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskPassCountByKey(
    mut env: JNIEnv,
    _this: JObject,
    missions_json: JString,
    main_counts_json: JString,
    app_counts_json: JString,
) -> jstring {
    let (Some(missions_json), Some(main_counts_json), Some(app_counts_json)) = (
        read_string(&mut env, &missions_json),
        read_string(&mut env, &main_counts_json),
        read_string(&mut env, &app_counts_json),
    ) else {
        return ptr::null_mut();
    };
    match task_pass::count_by_key(&missions_json, &main_counts_json, &app_counts_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskPassBuildRunnableWork(
    mut env: JNIEnv,
    _this: JObject,
    missions_json: JString,
    main_counts_json: JString,
    app_counts_json: JString,
    blocked_keys_json: JString,
    max_items: jint,
) -> jstring {
    let (Some(missions_json), Some(main_counts_json), Some(app_counts_json), Some(blocked_keys_json)) = (
        read_string(&mut env, &missions_json),
        read_string(&mut env, &main_counts_json),
        read_string(&mut env, &app_counts_json),
        read_string(&mut env, &blocked_keys_json),
    ) else {
        return ptr::null_mut();
    };
    match task_pass::build_runnable_work(
        &missions_json,
        &main_counts_json,
        &app_counts_json,
        &blocked_keys_json,
        i64::from(max_items),
    ) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskPassDecideNextPass(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    match task_pass::decide_next_pass(&input_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountExecutionPlan(
    mut env: JNIEnv,
    _this: JObject,
    accounts_json: JString,
) -> jstring {
    let Some(accounts_json) = read_string(&mut env, &accounts_json) else {
        return ptr::null_mut();
    };
    match account_planner::plan(&accounts_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillIsSupportedPaymentType(
    _env: JNIEnv,
    _this: JObject,
    payment_type: jint,
) -> jboolean {
    if water_consumption::is_supported_payment_type(i64::from(payment_type)) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillIsWaterBillRecord(
    mut env: JNIEnv,
    _this: JObject,
    record_json: JString,
) -> jboolean {
    let Some(record_json) = read_string(&mut env, &record_json) else {
        return 0;
    };
    if water_consumption::is_water_bill_record_json(&record_json) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillRecordKeys(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, water_consumption::bill_record_keys(&json_text))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillLatestSince(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    since_millis: jlong,
    expected_device_id: JString,
    excluded_keys_json: JString,
    include_zero: jboolean,
) -> jstring {
    let (Some(json_text), Some(expected_device_id), Some(excluded_keys_json)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &expected_device_id),
        read_string(&mut env, &excluded_keys_json),
    ) else {
        return ptr::null_mut();
    };
    match water_consumption::bill_latest_since(
        &json_text,
        since_millis,
        &expected_device_id,
        &excluded_keys_json,
        include_zero != 0,
    ) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillFromViewFull(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    bill_id: JString,
    since_millis: jlong,
    expected_device_id: JString,
    include_zero: jboolean,
) -> jstring {
    let (Some(json_text), Some(bill_id), Some(expected_device_id)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &bill_id),
        read_string(&mut env, &expected_device_id),
    ) else {
        return ptr::null_mut();
    };
    match water_consumption::bill_from_view_full(
        &json_text,
        &bill_id,
        since_millis,
        &expected_device_id,
        include_zero != 0,
    ) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillSettledIdSince(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    since_millis: jlong,
    expected_device_id: JString,
    excluded_keys_json: JString,
) -> jstring {
    let (Some(json_text), Some(expected_device_id), Some(excluded_keys_json)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &expected_device_id),
        read_string(&mut env, &excluded_keys_json),
    ) else {
        return ptr::null_mut();
    };
    match water_consumption::bill_settled_id_since(
        &json_text,
        since_millis,
        &expected_device_id,
        &excluded_keys_json,
    ) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterConsumptionRecordKeys(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, water_consumption::score_record_keys(&json_text))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterConsumptionLatestSince(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    since_millis: jlong,
    expected_device_id: JString,
    excluded_keys_json: JString,
) -> jstring {
    let (Some(json_text), Some(expected_device_id), Some(excluded_keys_json)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &expected_device_id),
        read_string(&mut env, &excluded_keys_json),
    ) else {
        return ptr::null_mut();
    };
    match water_consumption::score_latest_since(
        &json_text,
        since_millis,
        &expected_device_id,
        &excluded_keys_json,
    ) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceIdNormalize(
    mut env: JNIEnv,
    _this: JObject,
    raw: JString,
) -> jstring {
    let Some(raw) = read_string(&mut env, &raw) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, device_id::normalize(&raw))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTokenValidityFrom(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, token_validity::from_json(&json_text).to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTokenImportInspect(
    mut env: JNIEnv,
    _this: JObject,
    token: JString,
    probe_json: JString,
    request_error: JString,
) -> jstring {
    let (Some(token), Some(probe_json), Some(request_error)) = (
        read_string(&mut env, &token),
        read_string(&mut env, &probe_json),
        read_string(&mut env, &request_error),
    ) else {
        return ptr::null_mut();
    };
    match token_import::inspect(&token, &probe_json, &request_error) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTokenImportResolve(
    mut env: JNIEnv,
    _this: JObject,
    candidates_json: JString,
    expected_phone: JString,
    existing_main_token: JString,
    existing_app_token: JString,
) -> jstring {
    let (Some(candidates_json), Some(expected_phone), Some(existing_main_token), Some(existing_app_token)) = (
        read_string(&mut env, &candidates_json),
        read_string(&mut env, &expected_phone),
        read_string(&mut env, &existing_main_token),
        read_string(&mut env, &existing_app_token),
    ) else {
        return ptr::null_mut();
    };
    match token_import::resolve(
        &candidates_json,
        &expected_phone,
        &existing_main_token,
        &existing_app_token,
    ) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeRateLimiterReserve(
    env: JNIEnv,
    _this: JObject,
    has_previous: jboolean,
    previous_allowed_at: jlong,
    now_millis: jlong,
    minimum_interval_millis: jlong,
) -> jlongArray {
    let previous = if has_previous != 0 {
        Some(previous_allowed_at)
    } else {
        None
    };
    let (delay, next_allowed_at) = rate_limiter::reserve(previous, now_millis, minimum_interval_millis);
    let result: Result<JLongArray, jni::errors::Error> = (|| {
        let array = env.new_long_array(2)?;
        env.set_long_array_region(&array, 0, &[delay, next_allowed_at])?;
        Ok(array)
    })();
    match result {
        Ok(array) => array.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAppUpdatesParseVersion(
    mut env: JNIEnv,
    _this: JObject,
    value: JString,
) -> jstring {
    let Some(value) = read_string(&mut env, &value) else {
        return ptr::null_mut();
    };
    match app_updates::parse_version_json(&value) {
        Some(json) => to_jstring(&mut env, json),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAppUpdatesCompareVersions(
    mut env: JNIEnv,
    _this: JObject,
    left_json: JString,
    right_json: JString,
) -> jint {
    let (Some(left_json), Some(right_json)) = (
        read_string(&mut env, &left_json),
        read_string(&mut env, &right_json),
    ) else {
        return 0;
    };
    app_updates::compare_versions_json(&left_json, &right_json).unwrap_or(0)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAppUpdatesNewest(
    mut env: JNIEnv,
    _this: JObject,
    releases_json: JString,
    include_prereleases: jboolean,
) -> jstring {
    let Some(releases_json) = read_string(&mut env, &releases_json) else {
        return ptr::null_mut();
    };
    match app_updates::newest(&releases_json, include_prereleases != 0) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAppUpdatesShouldCheck(
    mut env: JNIEnv,
    _this: JObject,
    policy: JString,
    now: jlong,
    last: jlong,
) -> jboolean {
    let Some(policy) = read_string(&mut env, &policy) else {
        return 0;
    };
    if app_updates::should_check(&policy, now, last) {
        1
    } else {
        0
    }
}

fn with_auth_tagger<T>(
    env: &mut JNIEnv,
    action: impl FnOnce(&mut Option<&mut dyn FnMut(&str) -> Option<String>>) -> T,
) -> T {
    let mut tagger = |value: &str| -> Option<String> {
        let jvalue = env.new_string(value).ok()?;
        let obj = JObject::from(jvalue);
        let result = match env.call_static_method(
                "com/water/widget/AuthRedactor",
                "tagFor",
                "(Ljava/lang/String;)Ljava/lang/String;",
                &[JValue::Object(&obj)],
            ) {
            Ok(result) => result,
            Err(_) => {
                let _ = env.exception_clear();
                return None;
            }
        };
        let value = result.l().ok()?;
        if value.is_null() {
            return None;
        }
        let jstr = JString::from(value);
        env.get_string(&jstr).ok().map(Into::into)
    };
    let mut slot: Option<&mut dyn FnMut(&str) -> Option<String>> = Some(&mut tagger);
    action(&mut slot)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorIsSensitiveKey(
    mut env: JNIEnv,
    _this: JObject,
    key: JString,
) -> jboolean {
    let Some(key) = read_string(&mut env, &key) else {
        return 0;
    };
    if auth_redactor::is_sensitive_key(&key) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorIsSensitivePath(
    mut env: JNIEnv,
    _this: JObject,
    path: JString,
) -> jboolean {
    let Some(path) = read_string(&mut env, &path) else {
        return 0;
    };
    if auth_redactor::is_sensitive_path(&path) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorScrubFreeText(
    mut env: JNIEnv,
    _this: JObject,
    text: JString,
) -> jstring {
    let Some(text) = read_string(&mut env, &text) else {
        return ptr::null_mut();
    };
    let result = with_auth_tagger(&mut env, |tagger| {
        auth_redactor::scrub_free_text(&text, tagger)
    });
    to_jstring(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorMaskUrl(
    mut env: JNIEnv,
    _this: JObject,
    url: JString,
) -> jstring {
    let Some(url) = read_string(&mut env, &url) else {
        return ptr::null_mut();
    };
    let result = with_auth_tagger(&mut env, |tagger| auth_redactor::mask_url(&url, tagger));
    to_jstring(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorSummarize(
    mut env: JNIEnv,
    _this: JObject,
    body: JString,
) -> jstring {
    let Some(body) = read_string(&mut env, &body) else {
        return ptr::null_mut();
    };
    let result = with_auth_tagger(&mut env, |tagger| auth_redactor::summarize(&body, tagger));
    to_jstring(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAuthRedactorRedact(
    mut env: JNIEnv,
    _this: JObject,
    value: JString,
) -> jstring {
    let Some(value) = read_string(&mut env, &value) else {
        return ptr::null_mut();
    };
    let result = with_auth_tagger(&mut env, |tagger| auth_redactor::redact(&value, tagger));
    to_jstring(&mut env, result)
}

fn status_option(has_status: jboolean, status: jint) -> Option<i64> {
    if has_status != 0 {
        Some(i64::from(status))
    } else {
        None
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceStatusIsInUse(
    _env: JNIEnv,
    _this: JObject,
    has_status: jboolean,
    status: jint,
) -> jboolean {
    if device_status::is_in_use(status_option(has_status, status)) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceStatusIsStandby(
    _env: JNIEnv,
    _this: JObject,
    has_status: jboolean,
    status: jint,
) -> jboolean {
    if device_status::is_standby(status_option(has_status, status)) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceStatusIsAbnormal(
    _env: JNIEnv,
    _this: JObject,
    has_status: jboolean,
    status: jint,
) -> jboolean {
    if device_status::is_abnormal(status_option(has_status, status)) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDeviceStatusParse(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    expected_did: JString,
) -> jstring {
    let (Some(json_text), Some(expected_did)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &expected_did),
    ) else {
        return ptr::null_mut();
    };
    match device_status::parse(&json_text, &expected_did) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskNotificationFormat(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    match task_notification::format(&input_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLogReadableText(
    mut env: JNIEnv,
    _this: JObject,
    message: JString,
) -> jstring {
    let Some(message) = read_string(&mut env, &message) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, task_log::readable_text(&message))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLogFormat(
    mut env: JNIEnv,
    _this: JObject,
    raw: JString,
) -> jstring {
    let Some(raw) = read_string(&mut env, &raw) else {
        return ptr::null_mut();
    };
    match task_log::format(&raw) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLogAppend(
    mut env: JNIEnv,
    _this: JObject,
    logs_json: JString,
    raw: JString,
    max_entries: jint,
) -> jstring {
    let (Some(logs_json), Some(raw)) = (
        read_string(&mut env, &logs_json),
        read_string(&mut env, &raw),
    ) else {
        return ptr::null_mut();
    };
    match task_log::append(&logs_json, &raw, i64::from(max_entries)) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLogGroupByAccount(
    mut env: JNIEnv,
    _this: JObject,
    logs_json: JString,
) -> jstring {
    let Some(logs_json) = read_string(&mut env, &logs_json) else {
        return ptr::null_mut();
    };
    match task_log::group_by_account(&logs_json) {
        Ok(value) => to_jstring(&mut env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLogIsFailure(
    mut env: JNIEnv,
    _this: JObject,
    line: JString,
) -> jboolean {
    let Some(line) = read_string(&mut env, &line) else {
        return 0;
    };
    if task_log::is_failure(&line) {
        1
    } else {
        0
    }
}

fn jstring_result(env: &mut JNIEnv, result: Result<String, String>) -> jstring {
    match result {
        Ok(value) => to_jstring(env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunStart(
    mut env: JNIEnv,
    _this: JObject,
    lanes_json: JString,
) -> jstring {
    let Some(lanes_json) = read_string(&mut env, &lanes_json) else {
        return ptr::null_mut();
    };
    let result = task_run::start(&lanes_json);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunAppendLog(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    raw_line: JString,
) -> jstring {
    let (Some(state_json), Some(raw_line)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &raw_line),
    ) else {
        return ptr::null_mut();
    };
    let result = task_run::append_log(&state_json, &raw_line);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunUpdateLane(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    lane_id: jint,
    patch_json: JString,
) -> jstring {
    let (Some(state_json), Some(patch_json)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &patch_json),
    ) else {
        return ptr::null_mut();
    };
    let result = task_run::update_lane(&state_json, i64::from(lane_id), &patch_json);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunAddPoints(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    lane_id: jint,
    points: jint,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    let result = task_run::add_points(&state_json, i64::from(lane_id), i64::from(points));
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunCompleteLane(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    lane_id: jint,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    let result = task_run::complete_lane(&state_json, i64::from(lane_id));
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunFinish(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    partial: jboolean,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    let result = task_run::finish(&state_json, partial != 0);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunCancel(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    message: JString,
) -> jstring {
    let (Some(state_json), Some(message)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &message),
    ) else {
        return ptr::null_mut();
    };
    let result = task_run::cancel(&state_json, &message);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskRunFail(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    message: JString,
) -> jstring {
    let (Some(state_json), Some(message)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &message),
    ) else {
        return ptr::null_mut();
    };
    let result = task_run::fail(&state_json, &message);
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterEstimateText(
    mut env: JNIEnv,
    _this: JObject,
    score_equivalent: jint,
    volume_ml: jdouble,
    amount_yuan: jdouble,
) -> jstring {
    let text = water_estimate::water_text(score_equivalent, volume_ml, amount_yuan);
    to_jstring(&mut env, text)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetPaletteHsv(
    _env: JNIEnv,
    _this: JObject,
    h: jdouble,
    s: jdouble,
    v: jdouble,
) -> jint {
    widget_palette::hsv(h as f32, s as f32, v as f32)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetPaletteContainer(
    _env: JNIEnv,
    _this: JObject,
    hue: jdouble,
    dark: jboolean,
) -> jint {
    widget_palette::container(hue as f32, dark != 0)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetPaletteOnContainer(
    _env: JNIEnv,
    _this: JObject,
    hue: jdouble,
    dark: jboolean,
) -> jint {
    widget_palette::on_container(hue as f32, dark != 0)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetPaletteWithOpacity(
    _env: JNIEnv,
    _this: JObject,
    color: jint,
    percent: jint,
) -> jint {
    widget_palette::with_opacity(color, percent)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletParseWallets(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jstring {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::parse_wallets(&response_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletDashboardBalance(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
    endpoint_id: JString,
) -> jstring {
    let (Some(response_json), Some(endpoint_id)) = (
        read_string(&mut env, &response_json),
        read_string(&mut env, &endpoint_id),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::dashboard_balance(&response_json, &endpoint_id))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletParseProducts(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jstring {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::parse_products(&response_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletParseOrderId(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jstring {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::parse_order_id(&response_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletParsePaymentString(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jstring {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::parse_payment_string(&response_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletRechargeStatus(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
    order_id: JString,
) -> jint {
    let (Some(response_json), Some(order_id)) = (
        read_string(&mut env, &response_json),
        read_string(&mut env, &order_id),
    ) else {
        return 0;
    };
    match wallet::recharge_status(&response_json, &order_id) {
        Ok(status) => status as jint,
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletNormalizeRechargeText(
    mut env: JNIEnv,
    _this: JObject,
    text: JString,
) -> jstring {
    let Some(text) = read_string(&mut env, &text) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, wallet::normalize_recharge_text(&text))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletDisplayDescription(
    mut env: JNIEnv,
    _this: JObject,
    name: JString,
    description: JString,
) -> jstring {
    let (Some(name), Some(description)) = (
        read_string(&mut env, &name),
        read_string(&mut env, &description),
    ) else {
        return ptr::null_mut();
    };
    match wallet::display_description(&name, &description) {
        Some(value) => to_jstring(&mut env, value),
        None => ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletHasDiscount(
    _env: JNIEnv,
    _this: JObject,
    price: jdouble,
    has_original: jboolean,
    original_price: jdouble,
) -> jboolean {
    let original = if has_original != 0 {
        Some(original_price)
    } else {
        None
    };
    if wallet::has_discount(price, original) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletParseAlipayResult(
    mut env: JNIEnv,
    _this: JObject,
    result_json: JString,
) -> jstring {
    let Some(result_json) = read_string(&mut env, &result_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::parse_alipay_result(&result_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreExchangeRequestBody(
    mut env: JNIEnv,
    _this: JObject,
    endpoint_id: JString,
    score: jint,
) -> jstring {
    let Some(endpoint_id) = read_string(&mut env, &endpoint_id) else {
        return ptr::null_mut();
    };
    jstring_result(
        &mut env,
        wallet::score_request_body(&endpoint_id, i64::from(score)),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreExchangeTotalScore(
    mut env: JNIEnv,
    _this: JObject,
    unit_score: jint,
    quantity: jint,
    available: jint,
) -> jstring {
    match wallet::score_total(
        i64::from(unit_score),
        i64::from(quantity),
        i64::from(available),
    ) {
        Some(total) => to_jstring(&mut env, total.to_string()),
        None => to_jstring(&mut env, "null".to_string()),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreExchangeAvailableScore(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jint {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return 0;
    };
    match wallet::score_available(&response_json) {
        Ok(value) => value as jint,
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreExchangeBillId(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
) -> jstring {
    let Some(response_json) = read_string(&mut env, &response_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, wallet::score_bill_id(&response_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreExchangeIsCompleted(
    mut env: JNIEnv,
    _this: JObject,
    response_json: JString,
    expected_bill_id: JString,
) -> jboolean {
    let (Some(response_json), Some(expected_bill_id)) = (
        read_string(&mut env, &response_json),
        read_string(&mut env, &expected_bill_id),
    ) else {
        return 0;
    };
    match wallet::score_is_completed(&response_json, &expected_bill_id) {
        Ok(value) => {
            if value {
                1
            } else {
                0
            }
        }
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            0
        }
    }
}

fn with_day_key<T>(
    env: &mut JNIEnv,
    action: impl FnOnce(&mut dyn FnMut(i64) -> String) -> T,
) -> T {
    let mut day_key = |time_millis: i64| -> String {
        let result = match env.call_static_method(
            "com/water/widget/ui/UsageHistoryStore",
            "dayKeyFor",
            "(J)Ljava/lang/String;",
            &[JValue::Long(time_millis)],
        ) {
            Ok(value) => value,
            Err(_) => {
                let _ = env.exception_clear();
                return String::new();
            }
        };
        if let Ok(object) = result.l() {
            if !object.is_null() {
                let string = JString::from(object);
                let owned = match env.get_string(&string) {
                    Ok(text) => Some(String::from(text)),
                    Err(_) => {
                        let _ = env.exception_clear();
                        None
                    }
                };
                if let Some(text) = owned {
                    return text;
                }
            }
        }
        String::new()
    };
    action(&mut day_key)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUsageLedgerMerge(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    score_json: JString,
) -> jstring {
    let (Some(state_json), Some(score_json)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &score_json),
    ) else {
        return ptr::null_mut();
    };
    let result = with_day_key(&mut env, |day_key| {
        usage_ledger::merge(&state_json, &score_json, day_key)
    });
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUsageLedgerRecordLocal(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    history_key: JString,
    time_millis: jlong,
    amount: jint,
) -> jstring {
    let (Some(state_json), Some(history_key)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &history_key),
    ) else {
        return ptr::null_mut();
    };
    let result = with_day_key(&mut env, |day_key| {
        usage_ledger::record_local(
            &state_json,
            &history_key,
            time_millis,
            i64::from(amount),
            day_key,
        )
    });
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUsageLedgerHasBillTotal(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    bill_key: JString,
) -> jboolean {
    let (Some(state_json), Some(bill_key)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &bill_key),
    ) else {
        return 0;
    };
    match usage_ledger::has_bill_total(&state_json, &bill_key) {
        Ok(true) => 1,
        _ => 0,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUsageLedgerMarkBillWithoutCharge(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    bill_key: JString,
) -> jstring {
    let (Some(state_json), Some(bill_key)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &bill_key),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, usage_ledger::mark_bill_without_charge(&state_json, &bill_key))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUsageLedgerToUiState(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    today_key: JString,
    month_prefix: JString,
    year_prefix: JString,
    visible: jboolean,
    volume_ml: jdouble,
    amount_yuan: jdouble,
) -> jstring {
    let (Some(state_json), Some(today_key), Some(month_prefix), Some(year_prefix)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &today_key),
        read_string(&mut env, &month_prefix),
        read_string(&mut env, &year_prefix),
    ) else {
        return ptr::null_mut();
    };
    let result = usage_ledger::to_ui_state(
        &state_json,
        &today_key,
        &month_prefix,
        &year_prefix,
        visible != 0,
        volume_ml,
        amount_yuan,
    );
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLeaseTryAcquire(
    mut env: JNIEnv,
    _this: JObject,
    accounts_json: JString,
) -> jstring {
    let Some(accounts_json) = read_string(&mut env, &accounts_json) else {
        return ptr::null_mut();
    };
    match task_lease::try_acquire_global(&accounts_json) {
        Ok(Some(value)) => to_jstring(&mut env, value),
        Ok(None) => ptr::null_mut(),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskLeaseRelease(
    mut env: JNIEnv,
    _this: JObject,
    owner_id: jlong,
    keys_json: JString,
) -> jboolean {
    let Some(keys_json) = read_string(&mut env, &keys_json) else {
        return 0;
    };
    match task_lease::release_global(owner_id as u64, &keys_json) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalArgumentException", message);
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskUiStateBuild(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, task_ui::build_state(&input_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeLoginUiStateBuild(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, login_ui::build_state(&input_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeScoreUiStateBuild(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, score_ui::build_state(&input_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUseScoreEvaluateWrite(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jboolean {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return 0;
    };
    if use_score::evaluate_write(&json_text) { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUseScoreEvaluateRead(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    let raw = match use_score::evaluate_read(&json_text) {
        Some(1) => "1",
        Some(0) => "0",
        _ => "null",
    };
    to_jstring(&mut env, raw.to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUseScoreDecide(
    _env: JNIEnv,
    _this: JObject,
    has_server: jboolean,
    server_before: jint,
    desired: jboolean,
) -> jboolean {
    let server = if has_server != 0 {
        Some(i64::from(server_before))
    } else {
        None
    };
    if use_score::decide(server, desired != 0) { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUseScoreOutcome(
    mut env: JNIEnv,
    _this: JObject,
    write_ok: jboolean,
    has_server: jboolean,
    server_after: jint,
    desired: jboolean,
) -> jstring {
    let server = if has_server != 0 {
        Some(i64::from(server_after))
    } else {
        None
    };
    to_jstring(
        &mut env,
        use_score::outcome(write_ok != 0, server, desired != 0).to_string(),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeUseScoreReconcile(
    mut env: JNIEnv,
    _this: JObject,
    current_enabled: jboolean,
    current_confirmed: jboolean,
    account_key_blank: jboolean,
    has_server: jboolean,
    server_value: jint,
) -> jstring {
    let server = if has_server != 0 {
        Some(i64::from(server_value))
    } else {
        None
    };
    let result = use_score::reconcile_json(
        current_enabled != 0,
        current_confirmed != 0,
        account_key_blank != 0,
        server,
    );
    to_jstring(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeRechargeOrderBody(
    mut env: JNIEnv,
    _this: JObject,
    endpoint_id: JString,
    owner_id: JString,
    product_id: JString,
) -> jstring {
    let (Some(endpoint_id), Some(owner_id), Some(product_id)) = (
        read_string(&mut env, &endpoint_id),
        read_string(&mut env, &owner_id),
        read_string(&mut env, &product_id),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(
        &mut env,
        ilife_request::recharge_order_body(&endpoint_id, &owner_id, &product_id),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeSetUseScoreBody(
    mut env: JNIEnv,
    _this: JObject,
    enabled: jboolean,
) -> jstring {
    to_jstring(&mut env, ilife_request::set_use_score_body(enabled != 0))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeIsRetryable(
    mut env: JNIEnv,
    _this: JObject,
    method: JString,
    url: JString,
    has_url: jboolean,
) -> jboolean {
    let (Some(method), Some(url)) = (
        read_string(&mut env, &method),
        read_string(&mut env, &url),
    ) else {
        return 0;
    };
    let url_opt = if has_url != 0 { Some(url.as_str()) } else { None };
    if ilife_request::is_retryable(&method, url_opt) { 1 } else { 0 }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeClockOffset(
    mut env: JNIEnv,
    _this: JObject,
    server_date_millis: jlong,
    now_millis: jlong,
) -> jstring {
    let raw = match ilife_request::clock_offset(server_date_millis, now_millis) {
        Some(offset) => offset.to_string(),
        None => "null".to_string(),
    };
    to_jstring(&mut env, raw)
}

fn bill_log_result(env: &mut JNIEnv, result: Result<String, String>) -> jstring {
    match result {
        Ok(value) => to_jstring(env, value),
        Err(message) => {
            let _ = env.throw_new("java/lang/IllegalStateException", message);
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillLogList(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    let result = water_bill_log::list(&input_json);
    bill_log_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterBillLogPayment(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    bill_id: JString,
) -> jstring {
    let (Some(json_text), Some(bill_id)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &bill_id),
    ) else {
        return ptr::null_mut();
    };
    let result = water_bill_log::payment(&json_text, &bill_id);
    bill_log_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeRotatingLogAppend(
    mut env: JNIEnv,
    _this: JObject,
    dir_path: JString,
    prefix: JString,
    max_bytes: jlong,
    count: jint,
    current_size: jlong,
    bytes: JByteArray,
) -> jlong {
    let (Some(dir_path), Some(prefix)) = (
        read_string(&mut env, &dir_path),
        read_string(&mut env, &prefix),
    ) else {
        return current_size;
    };
    let Ok(bytes) = env.convert_byte_array(&bytes) else {
        return current_size;
    };
    diag_rotation::rotating_append(
        std::path::Path::new(&dir_path),
        &prefix,
        max_bytes,
        i64::from(count),
        current_size,
        &bytes,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTruncatingLogAppend(
    mut env: JNIEnv,
    _this: JObject,
    file_path: JString,
    max_bytes: jlong,
    keep_ratio: jdouble,
    current_size: jlong,
    bytes: JByteArray,
) -> jlong {
    let Some(file_path) = read_string(&mut env, &file_path) else {
        return current_size;
    };
    let Ok(bytes) = env.convert_byte_array(&bytes) else {
        return current_size;
    };
    diag_rotation::truncating_append(
        std::path::Path::new(&file_path),
        max_bytes,
        keep_ratio,
        current_size,
        &bytes,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountFromJson(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::from_json(&json_text))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountToJson(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::to_json(&state_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountSelectedDeviceId(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::selected_device_id(&state_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountHasDevices(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
) -> jboolean {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return 0;
    };
    match account::has_devices(&state_json) {
        Ok(true) => 1,
        _ => 0,
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountRememberedDevices(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::remembered_devices(&state_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountDeviceDisplayName(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    device_id: JString,
) -> jstring {
    let (Some(state_json), Some(device_id)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &device_id),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::device_display_name(&state_json, &device_id))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountSelectDevice(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    selected: JString,
) -> jstring {
    let (Some(state_json), Some(selected)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &selected),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::select_device(&state_json, &selected))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountRememberDevice(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    device_id: JString,
    device_name: JString,
) -> jstring {
    let (Some(state_json), Some(device_id), Some(device_name)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &device_id),
        read_string(&mut env, &device_name),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(
        &mut env,
        account::remember_device(&state_json, &device_id, &device_name),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountSetDeviceAlias(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    device_id: JString,
    alias: JString,
) -> jstring {
    let (Some(state_json), Some(device_id), Some(alias)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &device_id),
        read_string(&mut env, &alias),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(
        &mut env,
        account::set_device_alias(&state_json, &device_id, &alias),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountForgetDevice(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    device_id: JString,
) -> jstring {
    let (Some(state_json), Some(device_id)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &device_id),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::forget_device(&state_json, &device_id))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountUpdateScoreForToken(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    expected_token: JString,
    value: jint,
) -> jstring {
    let (Some(state_json), Some(expected_token)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &expected_token),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(
        &mut env,
        account::update_score_for_token(&state_json, &expected_token, i64::from(value)),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountInvalidateToken(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
    expected_token: JString,
    app: jboolean,
) -> jstring {
    let (Some(state_json), Some(expected_token)) = (
        read_string(&mut env, &state_json),
        read_string(&mut env, &expected_token),
    ) else {
        return ptr::null_mut();
    };
    jstring_result(
        &mut env,
        account::invalidate_token(&state_json, &expected_token, app != 0),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAccountToString(
    mut env: JNIEnv,
    _this: JObject,
    state_json: JString,
) -> jstring {
    let Some(state_json) = read_string(&mut env, &state_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, account::to_string(&state_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeDeviceStartResult(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, ilife_request::device_start_result(&json_text))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeDeviceStopResult(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    token: JString,
) -> jstring {
    let (Some(json_text), Some(token)) = (
        read_string(&mut env, &json_text),
        read_string(&mut env, &token),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, ilife_request::device_stop_result(&json_text, &token))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetDeviceActionLabel(
    mut env: JNIEnv,
    _this: JObject,
    has_session: jboolean,
    session_device_id: JString,
    phase_label: JString,
    has_did: jboolean,
    did: JString,
) -> jstring {
    let (Some(session_device_id), Some(phase_label), Some(did)) = (
        read_string(&mut env, &session_device_id),
        read_string(&mut env, &phase_label),
        read_string(&mut env, &did),
    ) else {
        return ptr::null_mut();
    };
    let did_opt = if has_did != 0 {
        Some(did.as_str())
    } else {
        None
    };
    let label = widget_text::device_action_label(
        has_session != 0,
        &session_device_id,
        &phase_label,
        did_opt,
    );
    to_jstring(&mut env, label)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetShortLabel(
    mut env: JNIEnv,
    _this: JObject,
    action: JString,
) -> jstring {
    let Some(action) = read_string(&mut env, &action) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, widget_text::short_label(&action))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWidgetTaskTexts(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, widget_text::build_texts(&input_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterNextPollDelayMillis(
    _env: JNIEnv,
    _this: JObject,
    elapsed_millis: jlong,
    fast_polls: jint,
) -> jlong {
    water_service::next_poll_delay_millis(elapsed_millis, fast_polls)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterScoreSinceMillis(
    _env: JNIEnv,
    _this: JObject,
    started_at: jlong,
    baseline_captured: jboolean,
) -> jlong {
    water_service::score_since_millis(started_at, baseline_captured != 0)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterIsSuccessStatus(
    mut env: JNIEnv,
    _this: JObject,
    status: JString,
    has_status: jboolean,
) -> jboolean {
    let status = if has_status != 0 {
        read_string(&mut env, &status)
    } else {
        None
    };
    if water_service::is_success_status(status.as_deref()) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterStartFailureDetail(
    mut env: JNIEnv,
    _this: JObject,
    status: JString,
    has_status: jboolean,
) -> jstring {
    let status = if has_status != 0 {
        read_string(&mut env, &status)
    } else {
        None
    };
    to_jstring(&mut env, water_service::start_failure_detail(status.as_deref()))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDiagRepeatProcess(
    mut env: JNIEnv,
    _this: JObject,
    text: JString,
    at: jlong,
) -> jstring {
    let Some(text) = read_string(&mut env, &text) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, diag_repeat::process_global(&text, at))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDiagRepeatReset(
    _env: JNIEnv,
    _this: JObject,
) {
    let _ = diag_repeat::reset_global();
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeTaskTodayDoneCounts(
    mut env: JNIEnv,
    _this: JObject,
    score_json: JString,
    start_millis: jlong,
) -> jstring {
    let Some(score_json) = read_string(&mut env, &score_json) else {
        return ptr::null_mut();
    };
    to_jstring(
        &mut env,
        task_done::today_done_counts(&score_json, start_millis),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeIlifeFavoriteResult(
    mut env: JNIEnv,
    _this: JObject,
    json_text: JString,
    remove: jboolean,
) -> jstring {
    let Some(json_text) = read_string(&mut env, &json_text) else {
        return ptr::null_mut();
    };
    to_jstring(
        &mut env,
        ilife_request::favorite_result(&json_text, remove != 0),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletAccountKey(
    mut env: JNIEnv,
    _this: JObject,
    phone: JString,
    app_token: JString,
) -> jstring {
    let (Some(phone), Some(app_token)) = (
        read_string(&mut env, &phone),
        read_string(&mut env, &app_token),
    ) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, wallet::account_key(&phone, &app_token))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletAccountDisplayName(
    mut env: JNIEnv,
    _this: JObject,
    name: JString,
    has_name: jboolean,
    phone: JString,
    has_phone: jboolean,
) -> jstring {
    let name = if has_name != 0 {
        read_string(&mut env, &name)
    } else {
        None
    };
    let phone = if has_phone != 0 {
        read_string(&mut env, &phone)
    } else {
        None
    };
    to_jstring(
        &mut env,
        wallet::account_display_name(name.as_deref(), phone.as_deref()),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWalletMoneyText(
    mut env: JNIEnv,
    _this: JObject,
    value: jdouble,
) -> jstring {
    to_jstring(&mut env, wallet::money_text(value))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDashboardSummaryFrom(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    let result = with_day_key(&mut env, |day_key| {
        dashboard_ui::summary_from(&input_json, day_key)
    });
    jstring_result(&mut env, result)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeDashboardAccountsFrom(
    mut env: JNIEnv,
    _this: JObject,
    input_json: JString,
) -> jstring {
    let Some(input_json) = read_string(&mut env, &input_json) else {
        return ptr::null_mut();
    };
    jstring_result(&mut env, dashboard_ui::accounts_from(&input_json))
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAutoTasksClampMinute(
    _env: JNIEnv,
    _this: JObject,
    value: jint,
) -> jint {
    auto_tasks::clamp_minute(value)
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAutoTasksNetworkRecoveryAllowed(
    _env: JNIEnv,
    _this: JObject,
    elapsed_millis: jlong,
) -> jboolean {
    if auto_tasks::network_recovery_allowed(elapsed_millis) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeAutoTasksCatchUpPlan(
    mut env: JNIEnv,
    _this: JObject,
    enabled: jboolean,
    attempt: jint,
) -> jstring {
    to_jstring(
        &mut env,
        auto_tasks::catch_up_plan(enabled != 0, attempt),
    )
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterControlCanStop(
    mut env: JNIEnv,
    _this: JObject,
    session_account_key: JString,
    session_device_id: JString,
    session_phase: JString,
    account: JString,
    device: JString,
) -> jboolean {
    let (
        Some(session_account_key),
        Some(session_device_id),
        Some(session_phase),
        Some(account),
        Some(device),
    ) = (
        read_string(&mut env, &session_account_key),
        read_string(&mut env, &session_device_id),
        read_string(&mut env, &session_phase),
        read_string(&mut env, &account),
        read_string(&mut env, &device),
    )
    else {
        return 0;
    };
    if water_control::can_stop(
        &session_account_key,
        &session_device_id,
        &session_phase,
        &account,
        &device,
    ) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeWaterControlIsCurrent(
    _env: JNIEnv,
    _this: JObject,
    has_current: jboolean,
    current_id: jlong,
    reservation_id: jlong,
) -> jboolean {
    if water_control::is_current_reservation(has_current != 0, current_id, reservation_id) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "system" fn Java_com_water_widget_RustCore_nativeMaskToken(
    mut env: JNIEnv,
    _this: JObject,
    token: JString,
) -> jstring {
    let Some(token) = read_string(&mut env, &token) else {
        return ptr::null_mut();
    };
    to_jstring(&mut env, auth_redactor::mask_token(&token))
}
