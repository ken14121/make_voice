//! 音声機器の一覧と、WASAPIの入出力ストリーム。
use windows::{
    core::*,
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::*,
        Media::Audio::*,
        System::{Com::{StructuredStorage::PropVariantToStringAlloc, *}, Performance::*, Threading::*},
    },
};

pub fn init_com() {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
}

/// 現在時刻(100ナノ秒単位、WASAPIの時刻と同じ基準)
pub fn now() -> i64 {
    let (mut c, mut f) = (0i64, 0i64);
    unsafe {
        let _ = QueryPerformanceCounter(&mut c);
        let _ = QueryPerformanceFrequency(&mut f);
    }
    (c as i128 * 10_000_000 / f as i128) as i64
}

#[derive(Clone)]
pub struct Dev { pub dev: IMMDevice, pub name: String, pub capture: bool }
unsafe impl Send for Dev {}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}
fn name_of(d: &IMMDevice) -> String {
    unsafe {
        let r = (|| -> Result<String> {
            let v = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?;
            let p = PropVariantToStringAlloc(&v)?;
            let s = String::from_utf16_lossy(p.as_wide());
            CoTaskMemFree(Some(p.0 as _));
            Ok(s)
        })();
        r.unwrap_or_default()
    }
}
fn flow(capture: bool) -> EDataFlow { if capture { eCapture } else { eRender } }

pub fn list(capture: bool) -> Result<Vec<Dev>> {
    unsafe {
        let c = enumerator()?.EnumAudioEndpoints(flow(capture), DEVICE_STATE_ACTIVE)?;
        (0..c.GetCount()?).map(|i| { let dev = c.Item(i)?; Ok(Dev { name: name_of(&dev), dev, capture }) }).collect()
    }
}
pub fn default(capture: bool, comm: bool) -> Option<Dev> {
    let role = if comm { eCommunications } else { eConsole };
    let dev = unsafe { enumerator().ok()?.GetDefaultAudioEndpoint(flow(capture), role).ok()? };
    Some(Dev { name: name_of(&dev), dev, capture })
}
pub fn is_virtual(n: &str) -> bool {
    let n = n.to_lowercase();
    ["cable", "vb-audio", "voicemeeter", "virtual"].iter().any(|k| n.contains(k))
}
pub fn find(capture: bool, part: &str) -> Option<Dev> {
    let p = part.to_lowercase();
    list(capture).ok()?.into_iter().find(|d| d.name.to_lowercase().contains(&p))
}
/// 物理マイク。既定が仮想ケーブルなら、仮想でない最初の機器を選ぶ
pub fn pick_mic(part: Option<&str>) -> Option<Dev> {
    if let Some(p) = part { return find(true, p); }
    default(true, true).filter(|d| !is_virtual(&d.name)).or_else(|| list(true).ok()?.into_iter().find(|d| !is_virtual(&d.name)))
}

pub struct Info { pub rate: u32, pub ch: u16, pub def_ms: f64, pub low: Option<(f64, f64)>, pub raw: bool }

fn client3(d: &Dev, raw: bool) -> Result<IAudioClient3> {
    unsafe {
        let c: IAudioClient3 = d.dev.Activate(CLSCTX_ALL, None)?;
        if raw {
            c.SetClientProperties(&AudioClientProperties {
                cbSize: size_of::<AudioClientProperties>() as u32,
                bIsOffload: false.into(),
                eCategory: AudioCategory_Other,
                Options: AUDCLNT_STREAMOPTIONS_RAW,
            })?;
        }
        Ok(c)
    }
}

struct Fmt(*mut WAVEFORMATEX);
impl Drop for Fmt { fn drop(&mut self) { unsafe { CoTaskMemFree(Some(self.0 as _)) } } }

pub fn info(d: &Dev) -> Result<Info> {
    unsafe {
        let c = client3(d, false)?;
        let f = Fmt(c.GetMixFormat()?);
        let (rate, ch) = ((*f.0).nSamplesPerSec, (*f.0).nChannels);
        let mut p = 0i64;
        c.GetDevicePeriod(Some(&mut p), None)?;
        let (mut a, mut b, mut m, mut x) = (0, 0, 0, 0);
        let low = c.GetSharedModeEnginePeriod(f.0, &mut a, &mut b, &mut m, &mut x).ok()
            .map(|_| (m as f64 * 1e3 / rate as f64, a as f64 * 1e3 / rate as f64));
        // 実際に開けるかどうかで、RAW入力への対応を判定する
        let raw = d.capture && Stream::open(d, &Mode { low: false, raw: true, loopback: false }).map(|s| s.raw).unwrap_or(false);
        Ok(Info { rate, ch, def_ms: p as f64 / 1e4, low, raw })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode { pub low: bool, pub raw: bool, pub loopback: bool }

pub struct Stream {
    pub client: IAudioClient3,
    pub ev: HANDLE,
    pub rate: u32,
    pub ch: usize,
    pub period: u32,
    pub buffer: u32,
    pub raw: bool,
}
unsafe impl Send for Stream {}
impl Drop for Stream { fn drop(&mut self) { unsafe { let _ = self.client.Stop(); let _ = CloseHandle(self.ev); } } }

impl Stream {
    /// 32bit浮動小数の共有モードで開く。短い周期やRAWに対応していなければ標準に戻す。
    pub fn open(d: &Dev, m: &Mode) -> Result<Self> {
        if m.low {
            if let Ok(s) = Self::open_low(d, m.raw && d.capture) { return Ok(s); }
            if m.raw { if let Ok(s) = Self::open_low(d, false) { return Ok(s); } }
        }
        if m.raw && d.capture { if let Ok(s) = Self::open_std(d, true, m.loopback) { return Ok(s); } }
        Self::open_std(d, false, m.loopback)
    }
    fn open_low(d: &Dev, raw: bool) -> Result<Self> {
        unsafe {
            let client = client3(d, raw)?;
            let f = Fmt(client.GetMixFormat()?);
            let (rate, ch, bits) = ((*f.0).nSamplesPerSec, (*f.0).nChannels, (*f.0).wBitsPerSample);
            if bits != 32 || rate % 48000 != 0 || rate / 48000 > 4 || (!d.capture && rate != 48000) {
                return Err(AUDCLNT_E_UNSUPPORTED_FORMAT.into());
            }
            let (mut a, mut b, mut lo, mut x) = (0, 0, 0, 0);
            client.GetSharedModeEnginePeriod(f.0, &mut a, &mut b, &mut lo, &mut x)?;
            client.InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, lo, f.0, None)?;
            Self::finish(client, rate, ch as usize, lo, raw)
        }
    }
    fn open_std(d: &Dev, raw: bool, loopback: bool) -> Result<Self> {
        unsafe {
            let client = client3(d, raw)?;
            let ch = 2u16;
            let f = WAVEFORMATEX { wFormatTag: 3, nChannels: ch, nSamplesPerSec: 48000, nAvgBytesPerSec: 48000 * 4 * ch as u32, nBlockAlign: 4 * ch, wBitsPerSample: 32, cbSize: 0 };
            let mut p = 0i64;
            client.GetDevicePeriod(Some(&mut p), None)?;
            let mut fl = AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            if loopback { fl |= AUDCLNT_STREAMFLAGS_LOOPBACK; }
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, fl, if d.capture || loopback { 1_000_000 } else { p * 3 }, 0, &f, None)?;
            Self::finish(client, 48000, ch as usize, (p * 48000 / 10_000_000) as u32, raw)
        }
    }
    fn finish(client: IAudioClient3, rate: u32, ch: usize, period: u32, raw: bool) -> Result<Self> {
        unsafe {
            let ev = CreateEventW(None, false, false, None)?;
            client.SetEventHandle(ev)?;
            let buffer = client.GetBufferSize()?;
            Ok(Self { client, ev, rate, ch, period, buffer, raw })
        }
    }
    pub fn start(&self) -> Result<()> { unsafe { self.client.Start() } }
    /// 次の周期まで待つ。false は時間切れ
    pub fn wait(&self, ms: u32) -> bool { unsafe { WaitForSingleObject(self.ev, ms) == WAIT_OBJECT_0 } }
    pub fn period_ms(&self) -> f64 { self.period as f64 * 1e3 / self.rate as f64 }
}

/// 音声スレッドの優先度を上げる
pub fn pro_audio() {
    let mut i = 0;
    unsafe { let _ = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut i); }
}

/// この録音デバイスを使用中のアプリ(プロセス番号と実行ファイル名)
pub fn users_of(d: &Dev) -> Result<Vec<(u32, String)>> {
    unsafe {
        let m: IAudioSessionManager2 = d.dev.Activate(CLSCTX_ALL, None)?;
        let e = m.GetSessionEnumerator()?;
        let mut v = vec![];
        for i in 0..e.GetCount()? {
            let s: IAudioSessionControl2 = e.GetSession(i)?.cast()?;
            if s.GetState()? != AudioSessionStateActive { continue; }
            let pid = s.GetProcessId().unwrap_or(0);
            if pid != 0 { v.push((pid, exe_name(pid))); }
        }
        Ok(v)
    }
}
pub fn exe_name(pid: u32) -> String {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return "?".into() };
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        if r.is_err() { return "?".into(); }
        String::from_utf16_lossy(&b[..n as usize]).rsplit('\\').next().unwrap_or("?").to_string()
    }
}
