package com.water.widget;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * 账户数据模型。对应一次 /acc/login 成功后的会话。
 *
 * 每个账户独立保存 token、用户信息、当前设备及最近使用的设备。
 * 公开字段为兼容既有调用方保留；设备迁移/记住/选择/别名/移除、JSON 持久化、
 * 显示名、token 失效与积分更新等纯逻辑已迁移到 Rust
 * （`rust/water-core/src/account.rs`），本类只负责字段与 JSON/JNI 适配。
 */
public class Account {
    public String phone;
    public String token;     // 主 token（支付宝小程序 / 短信登录）
    public String appToken;  // 设备控制登录信息
    public String uid;
    public String eid;
    public String name;
    public String deviceId;
    /** 最近一次刷新到的有效积分，供桌面小部件离线展示。 */
    public int score;
    /** 当前账户的设备列表。 */
    public List<String> recentDeviceIds = new ArrayList<>();
    /** 服务端返回的设备名称。 */
    public Map<String, String> deviceNames = new LinkedHashMap<>();
    /** 用户在本地设置的设备别名。 */
    public Map<String, String> deviceAliases = new LinkedHashMap<>();

    public Account() {}

    public Account(String phone) {
        this.phone = phone;
    }

    public JSONObject toJson() {
        try {
            return new JSONObject(RustCore.INSTANCE.accountToJson(stateJson().toString()));
        } catch (JSONException e) {
            return new JSONObject();
        }
    }

    public static Account fromJson(JSONObject o) {
        Account a = new Account();
        try {
            a.applyState(new JSONObject(RustCore.INSTANCE.accountFromJson(o.toString())));
        } catch (JSONException e) {
            throw new IllegalStateException("无法读取账户状态", e);
        }
        return a;
    }

    /** 是否已登录（有 token）。 */
    public boolean hasToken() {
        return token != null && !token.isEmpty();
    }

    /** 是否有官方 APP token。 */
    public boolean hasAppToken() {
        return appToken != null && !appToken.isEmpty();
    }

    /** Apply background metadata only while its credential still belongs to this account. */
    public boolean updateScoreForToken(String expectedToken, int value) {
        try {
            JSONObject out = new JSONObject(RustCore.INSTANCE.accountUpdateScoreForToken(
                    stateJson().toString(), n(expectedToken), value));
            if (!out.optBoolean("changed", false)) return false;
            applyState(out.optJSONObject("state"));
            return true;
        } catch (JSONException e) {
            return false;
        }
    }

    public boolean invalidateToken(String expectedToken, boolean app) {
        try {
            JSONObject out = new JSONObject(RustCore.INSTANCE.accountInvalidateToken(
                    stateJson().toString(), n(expectedToken), app));
            if (!out.optBoolean("changed", false)) return false;
            applyState(out.optJSONObject("state"));
            return true;
        } catch (JSONException e) {
            return false;
        }
    }

    /** 是否已选择出水设备。 */
    public boolean hasDevices() {
        return RustCore.INSTANCE.accountHasDevices(stateJson().toString());
    }

    /** 当前选择的设备；旧数据缺少显式选择时回退到最近设备。 */
    public String selectedDeviceId() {
        return RustCore.INSTANCE.accountSelectedDeviceId(stateJson().toString());
    }

    /** 选择设备，并将它移到最近设备列表首位。 */
    public void selectDevice(String selectedDeviceId) {
        if (!notEmpty(selectedDeviceId)) return;
        try {
            applyState(new JSONObject(RustCore.INSTANCE.accountSelectDevice(
                    stateJson().toString(), selectedDeviceId)));
        } catch (JSONException ignored) {
        }
    }

    /** 记录设备，不限制界面可展示的设备数量。 */
    public void rememberDevice(String deviceId) {
        rememberDevice(deviceId, "");
    }

    /** 记录设备，并更新服务端返回的名称。 */
    public void rememberDevice(String deviceId, String deviceName) {
        if (!notEmpty(deviceId)) return;
        try {
            applyState(new JSONObject(RustCore.INSTANCE.accountRememberDevice(
                    stateJson().toString(), deviceId, n(deviceName))));
        } catch (JSONException ignored) {
        }
    }

    public String deviceDisplayName(String deviceId) {
        return RustCore.INSTANCE.accountDeviceDisplayName(
                stateJson().toString(), deviceId == null ? "" : deviceId);
    }

    public void setDeviceAlias(String deviceId, String alias) {
        if (!notEmpty(deviceId)) return;
        try {
            applyState(new JSONObject(RustCore.INSTANCE.accountSetDeviceAlias(
                    stateJson().toString(), deviceId, n(alias))));
        } catch (JSONException ignored) {
        }
    }

    public void forgetDevice(String forgottenDeviceId) {
        if (!notEmpty(forgottenDeviceId)) return;
        try {
            applyState(new JSONObject(RustCore.INSTANCE.accountForgetDevice(
                    stateJson().toString(), forgottenDeviceId)));
        } catch (JSONException ignored) {
        }
    }

    public List<String> rememberedDevices() {
        List<String> out = new ArrayList<>();
        try {
            JSONArray arr = new JSONArray(RustCore.INSTANCE.accountRememberedDevices(stateJson().toString()));
            for (int i = 0; i < arr.length(); i++) out.add(arr.optString(i, ""));
        } catch (JSONException ignored) {
        }
        return out;
    }

    private JSONObject stateJson() {
        try {
            return new JSONObject()
                    .put("phone", n(phone))
                    .put("token", n(token))
                    .put("appToken", n(appToken))
                    .put("uid", n(uid))
                    .put("eid", n(eid))
                    .put("name", n(name))
                    .put("deviceId", n(deviceId))
                    .put("score", score)
                    .put("recentDeviceIds", new JSONArray(recentDeviceIds == null ? new ArrayList<String>() : recentDeviceIds))
                    .put("deviceNames", mapJson(deviceNames))
                    .put("deviceAliases", mapJson(deviceAliases));
        } catch (JSONException e) {
            throw new IllegalStateException("无法序列化账户状态", e);
        }
    }

    private void applyState(JSONObject state) {
        if (state == null) return;
        phone = state.optString("phone", "");
        token = state.optString("token", "");
        appToken = state.optString("appToken", "");
        uid = state.optString("uid", "");
        eid = state.optString("eid", "");
        name = state.optString("name", "");
        deviceId = state.optString("deviceId", "");
        score = state.optInt("score", 0);
        recentDeviceIds = new ArrayList<>();
        JSONArray recent = state.optJSONArray("recentDeviceIds");
        if (recent != null) {
            for (int i = 0; i < recent.length(); i++) {
                String id = recent.optString(i, "");
                if (notEmpty(id)) recentDeviceIds.add(id);
            }
        }
        deviceNames = new LinkedHashMap<>();
        readMap(state.optJSONObject("deviceNames"), deviceNames);
        deviceAliases = new LinkedHashMap<>();
        readMap(state.optJSONObject("deviceAliases"), deviceAliases);
    }

    private static boolean notEmpty(String s) {
        return s != null && !s.isEmpty();
    }

    private static String n(String s) {
        return s == null ? "" : s;
    }

    private static JSONObject mapJson(Map<String, String> values) throws JSONException {
        JSONObject out = new JSONObject();
        if (values != null) {
            for (Map.Entry<String, String> entry : values.entrySet()) {
                if (notEmpty(entry.getKey()) && notEmpty(entry.getValue())) {
                    out.put(entry.getKey(), entry.getValue());
                }
            }
        }
        return out;
    }

    private static void readMap(JSONObject json, Map<String, String> out) {
        if (json == null) return;
        Iterator<String> keys = json.keys();
        while (keys.hasNext()) {
            String key = keys.next();
            String value = json.optString(key, "");
            if (notEmpty(key) && notEmpty(value)) out.put(key, value);
        }
    }

    @Override
    public String toString() {
        return RustCore.INSTANCE.accountToString(stateJson().toString());
    }
}
