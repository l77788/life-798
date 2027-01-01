package com.water.widget

import org.junit.Assert.*
import org.junit.Test
import org.json.JSONObject
import java.time.ZonedDateTime

class AutomationTest {
    @Test fun dailyAlarmChoosesAFutureInstantAndRollsToTomorrowAtTheBoundary() {
        val before = ZonedDateTime.parse("2026-09-30T08:59:59+08:00[Asia/Shanghai]")
        assertEquals("2026-09-30T09:00+08:00[Asia/Shanghai]", AutoTasks.nextRun(before, 540).toString())
        assertEquals(1, AutoTasks.nextRun(before.plusSeconds(1), 540).dayOfMonth)
        val gap = ZonedDateTime.parse("2026-03-08T01:00:00-05:00[America/New_York]")
        assertTrue(AutoTasks.nextRun(gap, 150).isAfter(gap))
    }

    @Test fun stopDeviceRequiresTheRunningSessionOwnerAndStaleCallbacksCannotClearANewSession() {
        val session = WaterControlSession(1, "account-a", "device-a", WaterControlPhase.RUNNING)
        assertTrue(session.canStop("account-a", "device-a"))
        assertFalse(session.canStop("account-b", "device-a"))
        assertFalse(session.canStop("account-a", "device-b"))
        assertFalse(session.copy(phase = WaterControlPhase.STARTING).canStop("account-a", "device-a"))
        assertFalse(session.copy(phase = WaterControlPhase.STOPPING).canStop("account-a", "device-a"))
        try {
            WaterControl.start(2, "account-b", "device-b")
            WaterControl.clear(1)
            WaterControl.setPhase(1, WaterControlPhase.RUNNING)
            assertEquals(2L, WaterControl.current()?.reservationId)
            assertEquals(WaterControlPhase.STARTING, WaterControl.current()?.phase)
        } finally {
            WaterControl.clear(2)
        }
    }

    @Test fun catchUpPlanAndNetworkRecoveryGraceStayInSyncWithRustCore() {
        val disabled = JSONObject(RustCore.autoTasksCatchUpPlan(false, 0))
        assertEquals("disabled", disabled.getString("action"))

        val expectedDelays = longArrayOf(900_000L, 1_800_000L, 3_600_000L, 7_200_000L, 14_400_000L)
        for (attempt in expectedDelays.indices) {
            val plan = JSONObject(RustCore.autoTasksCatchUpPlan(true, attempt))
            assertEquals("schedule", plan.getString("action"))
            assertEquals(expectedDelays[attempt], plan.getLong("delayMs"))
            assertEquals(attempt + 1, plan.getInt("nextAttempt"))
            assertEquals(5, plan.getInt("attemptCount"))
        }
        val exhausted = JSONObject(RustCore.autoTasksCatchUpPlan(true, 5))
        assertEquals("exhausted", exhausted.getString("action"))
        assertEquals(5, exhausted.getInt("attemptCount"))

        assertFalse(RustCore.autoTasksNetworkRecoveryAllowed(89_999L))
        assertTrue(RustCore.autoTasksNetworkRecoveryAllowed(90_000L))
        assertEquals(0, RustCore.autoTasksClampMinute(-1))
        assertEquals(1439, RustCore.autoTasksClampMinute(2000))
    }
}
