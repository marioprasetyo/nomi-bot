package ai.nomibot.app.ui

import kotlin.test.Test
import kotlin.test.assertEquals

class CommonWidgetsTest {
    @Test
    fun phase_label_maps_all_known_phases_and_defaults_to_idle() {
        assertEquals("Thinking", phaseLabel("thinking"))
        assertEquals("Using tool", phaseLabel("calling_tool"))
        assertEquals("Writing", phaseLabel("writing_reply"))
        assertEquals("Needs approval", phaseLabel("waiting_approval"))
        assertEquals("Waiting for answer", phaseLabel("waiting_answer"))
        assertEquals("Retrying", phaseLabel("retrying"))
        assertEquals("Compacting", phaseLabel("compacting"))
        assertEquals("Stopped", phaseLabel("stopped"))
        assertEquals("Issue", phaseLabel("failed"))
        assertEquals("Idle", phaseLabel("idle"))
        assertEquals("Idle", phaseLabel("unknown_future_phase"))
    }
}
