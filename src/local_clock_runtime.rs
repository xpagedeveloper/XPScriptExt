// Native local calendar conversion. The supported Unix targets use 64-bit time_t.
#[cfg(all(target_pointer_width="64",any(target_os="linux",target_os="macos")))]
fn local_now()->BasicDate {
    use std::{ffi::{c_char,c_int,c_long},mem::MaybeUninit,time::{SystemTime,UNIX_EPOCH}};
    #[repr(C)]
    struct Tm {sec:c_int,min:c_int,hour:c_int,mday:c_int,mon:c_int,year:c_int,wday:c_int,yday:c_int,isdst:c_int,gmtoff:c_long,zone:*const c_char}
    extern "C" {fn localtime_r(time:*const i64,out:*mut Tm)->*mut Tm;}
    let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_else(|_|script_error(5,"system clock before Unix epoch"));
    let seconds=i64::try_from(now.as_secs()).unwrap_or_else(|_|script_error(6,"system clock out of range"));
    let mut tm=MaybeUninit::<Tm>::uninit();
    // SAFETY: the C layout matches tm on supported 64-bit Linux/macOS targets.
    // localtime_r initializes the caller-owned output on a non-null return.
    let tm=unsafe {
        if localtime_r(&seconds,tm.as_mut_ptr()).is_null(){script_error(5,"local time conversion failed");}
        tm.assume_init()
    };
    BasicDate::from_parts(i64::from(tm.year)+1900,i64::from(tm.mon)+1,i64::from(tm.mday),
        i64::from(tm.hour),i64::from(tm.min),i64::from(tm.sec),i64::from(now.subsec_millis())).unwrap_or_else(||script_error(5,"invalid local system date"))
}
#[cfg(windows)]
fn local_now()->BasicDate {
    use std::mem::MaybeUninit;
    #[repr(C)]
    struct SystemTime {year:u16,month:u16,day_of_week:u16,day:u16,hour:u16,minute:u16,second:u16,millis:u16}
    #[link(name="kernel32")]
    extern "system" {fn GetLocalTime(out:*mut SystemTime);}
    let mut t=MaybeUninit::<SystemTime>::uninit();
    // SAFETY: GetLocalTime fills the caller-owned SYSTEMTIME structure.
    let t=unsafe {GetLocalTime(t.as_mut_ptr());t.assume_init()};
    BasicDate::from_parts(t.year.into(),t.month.into(),t.day.into(),t.hour.into(),t.minute.into(),t.second.into(),t.millis.into()).unwrap_or_else(||script_error(5,"invalid local system date"))
}
#[cfg(not(any(windows,all(target_pointer_width="64",any(target_os="linux",target_os="macos")))))]
fn local_now()->BasicDate {script_error(5,"local time unsupported on this target")}


