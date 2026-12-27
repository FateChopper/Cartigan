//! How long the graphics chip works on a frame.

use std::collections::VecDeque;

use glow::HasContext;

const TIME_ELAPSED: u32 = 0x88BF;
/// Set when something, like a new clock speed, made the times worthless.
const DISJOINT: u32 = 0x8FBB;
/// Frames whose time may still be on its way. One more goes without.
const MOST: usize = 6;

/// Measures without ever waiting for the chip. An answer comes a few frames later.
pub(crate) struct Clock {
    asked: VecDeque<glow::Query>,
    free: Vec<glow::Query>,
    runs: bool,
}

impl Clock {
    /// `None` where the driver can't tell.
    pub(crate) fn new(gl: &glow::Context) -> Option<Self> {
        let known = gl.supported_extensions().contains("GL_EXT_disjoint_timer_query");
        known.then(|| Self { asked: VecDeque::new(), free: Vec::new(), runs: false })
    }

    /// # Safety
    /// The context has to be current, here and in the other two.
    pub(crate) unsafe fn begin(&mut self, gl: &glow::Context) {
        // A frame that failed didn't get to its end.
        // SAFETY: as above.
        unsafe { self.end(gl) };
        if self.asked.len() >= MOST {
            return;
        }
        // SAFETY: as above. No other query runs any more.
        unsafe {
            let Some(query) = self.free.pop().or_else(|| gl.create_query().ok()) else { return };
            gl.begin_query(TIME_ELAPSED, query);
            self.asked.push_back(query);
        }
        self.runs = true;
    }

    pub(crate) unsafe fn end(&mut self, gl: &glow::Context) {
        if std::mem::take(&mut self.runs) {
            // SAFETY: as for `begin`.
            unsafe { gl.end_query(TIME_ELAPSED) };
        }
    }

    /// Seconds of the frames that are known by now.
    pub(crate) unsafe fn take(&mut self, gl: &glow::Context) -> Vec<f32> {
        // SAFETY: as for `begin`.
        unsafe { self.end(gl) };
        let mut known = Vec::new();
        // SAFETY: as for `begin`. The queries in `asked` have ended.
        unsafe {
            while let Some(&query) = self.asked.front() {
                if gl.get_query_parameter_u32(query, glow::QUERY_RESULT_AVAILABLE) == 0 {
                    break;
                }
                known.push(gl.get_query_parameter_u32(query, glow::QUERY_RESULT) as f32 / 1e9);
                self.asked.pop_front();
                self.free.push(query);
            }
            if !known.is_empty() && gl.get_parameter_i32(DISJOINT) != 0 {
                known.clear();
            }
        }
        known
    }

    pub(crate) unsafe fn delete(mut self, gl: &glow::Context) {
        // SAFETY: as for `begin`.
        unsafe { self.end(gl) };
        for query in self.asked.into_iter().chain(self.free) {
            // SAFETY: as for `begin`.
            unsafe { gl.delete_query(query) };
        }
    }
}
