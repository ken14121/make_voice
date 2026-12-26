//! Signalsmith Stretch(MIT)の呼び出し。
use crate::Shifter;
use std::ffi::c_void;

extern "C" {
    fn ss_new(block: i32, interval: i32) -> *mut c_void;
    fn ss_free(s: *mut c_void);
    fn ss_latency(s: *const c_void) -> i32;
    fn ss_set(s: *mut c_void, pitch: f32, formant: f32);
    fn ss_process(s: *mut c_void, input: *const f32, out: *mut f32, n: i32);
}

pub struct Stretch(*mut c_void);
// 1つのスレッドからだけ使う(&mut self 経由)ため、移動は安全
unsafe impl Send for Stretch {}

impl Stretch {
    pub fn new(block: usize, interval: usize, pitch: f32, formant: f32) -> Self {
        let p = unsafe { ss_new(block as i32, interval as i32) };
        assert!(!p.is_null());
        unsafe { ss_set(p, pitch, formant) };
        Self(p)
    }
}
impl Drop for Stretch {
    fn drop(&mut self) {
        unsafe { ss_free(self.0) }
    }
}
impl Shifter for Stretch {
    fn process(&mut self, input: &[f32], out: &mut [f32]) {
        assert_eq!(input.len(), out.len());
        unsafe { ss_process(self.0, input.as_ptr(), out.as_mut_ptr(), input.len() as i32) }
    }
    fn latency(&self) -> usize {
        unsafe { ss_latency(self.0) as usize }
    }
}
