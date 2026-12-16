// Gregorian date/time without a time zone, in milliseconds since 0001-01-01.
const DAY_MS: i64 = 86_400_000;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct BasicDate(i64);
impl BasicDate {
    const MIN: Self = Self(0);
    const MAX_MS: i64 = Self::days_before_year(10000)*DAY_MS-1;
    const OA_EPOCH_MS: i64 = (Self::days_before_year(1900)-2)*DAY_MS;
    fn leap(y:i64)->bool { y%4==0 && (y%100!=0 || y%400==0) }
    const fn days_before_year(y:i64)->i64 { let n=y-1; 365*n+n/4-n/100+n/400 }
    fn month_days(y:i64,m:i64)->i64 {
        match m {1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if Self::leap(y){29}else{28},_=>0}
    }
    fn from_parts(y:i64,m:i64,d:i64,h:i64,min:i64,s:i64,ms:i64)->Option<Self> {
        if !(1..=9999).contains(&y)||!(1..=12).contains(&m)||d<1||d>Self::month_days(y,m)
            || !(0..24).contains(&h)||!(0..60).contains(&min)||!(0..60).contains(&s)||!(0..1000).contains(&ms) {return None;}
        let days=Self::days_before_year(y)+(1..m).map(|i|Self::month_days(y,i)).sum::<i64>()+d-1;
        Some(Self(days*DAY_MS+((h*60+min)*60+s)*1000+ms))
    }
    fn parts(self)->(i64,i64,i64,i64,i64,i64,i64) {
        let days=self.0/DAY_MS; let mut lo=1;let mut hi=10000;
        while hi-lo>1 {let mid=(lo+hi)/2;if Self::days_before_year(mid)<=days{lo=mid}else{hi=mid}}
        let mut day=days-Self::days_before_year(lo);let mut m=1;
        while day>=Self::month_days(lo,m){day-=Self::month_days(lo,m);m+=1;}
        let t=self.0%DAY_MS;
        (lo,m,day+1,t/3_600_000,t/60_000%60,t/1000%60,t%1000)
    }
    fn from_oa(n:f64)->Option<Self> {
        if !n.is_finite() || n<=-657435.0 || n>=2958466.0 {return None;}
        let mut ms=(n*DAY_MS as f64).round() as i64;
        // OLE negative serial fractions encode a positive time of day.
        if ms<0 {ms-=2*(ms%DAY_MS);}
        let total=ms.checked_add(Self::OA_EPOCH_MS)?;
        if (0..=Self::MAX_MS).contains(&total){Some(Self(total))}else{None}
    }
    fn to_oa(self)->f64 {
        if self.0==0 {return 0.0;}
        let total=if self.0<DAY_MS {self.0+Self::OA_EPOCH_MS}else{self.0};
        if total<Self::days_before_year(100)*DAY_MS{script_error(6,"Date outside OLE Automation range");}
        let mut ms=total-Self::OA_EPOCH_MS;
        if ms<0 {let fraction=ms%DAY_MS;if fraction!=0 {ms-=2*(DAY_MS+fraction);}}
        ms as f64/DAY_MS as f64
    }
    fn render(self)->String {
        let (y,m,d,h,min,s,ms)=self.parts();
        let base=format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}");
        if ms==0 {base} else {format!("{base}.{ms:03}")}
    }
    // shortcut: invariant ISO date/time text only; extend with culture-aware
    // parsing when the language gains an explicit locale contract.
    fn parse(s:&str)->Option<Self> {
        fn field(s:&str,width:usize)->Option<i64> {
            if s.len()==width && s.bytes().all(|c|c.is_ascii_digit()) {s.parse().ok()}else{None}
        }
        let s=s.trim();
        let (date,time)=s.split_once(['T',' ']).unwrap_or((s,"00:00:00"));
        let mut d=date.split('-');
        let y=field(d.next()?,4)?;let m=field(d.next()?,2)?;let day=field(d.next()?,2)?;
        if d.next().is_some(){return None;}
        let mut t=time.split(':');
        let h=field(t.next()?,2)?;let min=field(t.next()?,2)?;
        let second=t.next().unwrap_or("00");
        if t.next().is_some(){return None;}
        let (seconds,fraction)=second.split_once('.').unwrap_or((second,""));
        let sec=field(seconds,2)?;
        let ms=if fraction.is_empty() {
            if second.contains('.') {return None;}
            0
        }else{
            if fraction.len()>3{return None;}
            field(fraction,fraction.len())?*10i64.pow(3-fraction.len() as u32)
        };
        Self::from_parts(y,m,day,h,min,sec,ms)
    }
}
fn date_value(v:&V)->BasicDate {
    match v {
        V::Date(d)=>*d,
        V::Null=>script_error(13,"cannot convert Null to Date"),
        V::Str(s)=> {
            if let Ok(n)=s.trim().parse::<f64>() {BasicDate::from_oa(n).unwrap_or_else(||script_error(13,"invalid OLE Automation Date"))}
            else{BasicDate::parse(s).unwrap_or_else(||script_error(13,"invalid Date"))}
        }
        V::Bool(b)=>BasicDate::from_oa(if *b {1.0}else{0.0}).unwrap(),
        _=>BasicDate::from_oa(number(v)).unwrap_or_else(||script_error(13,"invalid OLE Automation Date")),
    }
}
fn is_date(v:&V)->bool {
    match v {V::Date(_)=>true,V::Str(s)=>BasicDate::parse(s).is_some(),_=>false}
}

fn checked_date(ms:i64)->BasicDate {
    if !(0..=BasicDate::MAX_MS).contains(&ms){script_error(6,"Date out of range");}
    BasicDate(ms)
}
fn date_integer(v:&V)->i64 { i64::from(i32::try_from(integer(v)).unwrap_or_else(|_|script_error(6,"Integer overflow"))) }
fn date_number(args:&[V])->BasicDate {
    let y=date_integer(&args[0]);let m=date_integer(&args[1]);let d=date_integer(&args[2]);
    if !(1..=9999).contains(&y){script_error(5,"DateNumber year out of range");}
    let offset=m-1;
    if !(-120000..=120000).contains(&offset){script_error(5,"DateNumber month out of range");}
    let month=(y-1)*12+offset;
    let first=BasicDate::from_parts(month.div_euclid(12)+1,month.rem_euclid(12)+1,1,0,0,0,0).unwrap_or_else(||script_error(5,"DateNumber month out of range"));
    checked_date(first.0+(d-1)*DAY_MS)
}
fn time_number(args:&[V])->BasicDate {
    let h=date_integer(&args[0]);let m=date_integer(&args[1]);let s=date_integer(&args[2]);
    checked_date(BasicDate::OA_EPOCH_MS+((h*60+m)*60+s)*1000)
}
fn date_builtin(name:&str,args:&[V])->V {
    match name {
        "now"=>V::Date(local_now()),
        "today"|"date"=>{let d=local_now();V::Date(BasicDate(d.0/DAY_MS*DAY_MS))},
        "time"=>V::Date(BasicDate(BasicDate::OA_EPOCH_MS+local_now().0%DAY_MS)),
        "datenumber"=>V::Date(date_number(args)),
        "timenumber"=>V::Date(time_number(args)),
        "datevalue"=>V::Date(BasicDate(date_value(&args[0]).0/DAY_MS*DAY_MS)),
        "timevalue"=>{
            let d=match &args[0] {
                V::Str(s) if s.contains(':') && !s.contains('-') => BasicDate::parse(&format!("1899-12-30 {}",s.trim())).unwrap_or_else(||script_error(13,"invalid TimeValue")),
                v=>date_value(v),
            };
            V::Date(BasicDate(BasicDate::OA_EPOCH_MS+d.0%DAY_MS))
        }
        _=>{
            let (y,m,d,h,min,s,_)=date_value(&args[0]).parts();
            V::Integer(match name {"year"=>y,"month"=>m,"day"=>d,"hour"=>h,"minute"=>min,"second"=>s,_=>unreachable!()} as i32)
        }
    }
}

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


fn first_weekday(v: Option<&V>) -> i64 {
    let n=v.map(date_integer).unwrap_or(1);
    if !(1..=7).contains(&n){script_error(5,"first weekday must be 1 through 7");}
    n
}
fn weekday(d: BasicDate, first: i64) -> i64 {
    (d.0/DAY_MS+2-first).rem_euclid(7)+1
}
fn iso_week(d: BasicDate) -> i64 {
    let day=d.0/DAY_MS;
    // The Thursday determines the ISO week-year. Jan 4 always lies in week 1.
    let thursday=day+3-day.rem_euclid(7);
    let (year,_,_,_,_,_,_)=d.parts();
    let week_year=if thursday<BasicDate::days_before_year(year) {year-1}
        else if thursday>=BasicDate::days_before_year(year+1) {year+1}
        else {year};
    let jan4=BasicDate::days_before_year(week_year)+3;
    (day-(jan4-jan4.rem_euclid(7))).div_euclid(7)+1
}
fn add_calendar_months(d: BasicDate, months: i64) -> BasicDate {
    let (y,m,day,h,min,s,ms)=d.parts();
    let index=(y-1)*12+m-1+months;
    let year=index.div_euclid(12)+1;
    let month=index.rem_euclid(12)+1;
    BasicDate::from_parts(year,month,day.min(BasicDate::month_days(year,month)),h,min,s,ms)
        .unwrap_or_else(||script_error(6,"DateAdd out of range"))
}
fn add_date(interval: &str, amount: &V, d: BasicDate) -> BasicDate {
    let n=number(amount);
    let rounded=date_integer(amount);
    let offset=match interval {
        "yyyy"=>return add_calendar_months(d,rounded*12),
        "q"=>return add_calendar_months(d,rounded*3),
        "m"=>return add_calendar_months(d,rounded),
        "y"|"d"|"w"=>rounded.checked_mul(DAY_MS),
        "ww"=>rounded.checked_mul(7*DAY_MS),
        "h"|"n"|"s"=>{
            let unit=match interval {"h"=>3_600_000.0,"n"=>60_000.0,_=>1000.0};
            let ms=(n*unit).round();
            if !ms.is_finite() || ms.abs()>BasicDate::MAX_MS as f64{script_error(6,"DateAdd out of range");}
            Some(ms as i64)
        },
        _=>script_error(5,"unsupported date interval"),
    }.unwrap_or_else(||script_error(6,"DateAdd overflow"));
    checked_date(d.0.checked_add(offset).unwrap_or_else(||script_error(6,"DateAdd overflow")))
}
fn diff_date(interval: &str, a: BasicDate, b: BasicDate) -> i64 {
    let (ay,am,_,_,_,_,_)=a.parts();
    let (by,bm,_,_,_,_,_)=b.parts();
    let span=b.0-a.0;
    match interval {
        "yyyy"=>by-ay,
        "q"=>(by-ay)*4+(bm-1)/3-(am-1)/3,
        "m"=>(by-ay)*12+bm-am,
        "y"|"d"=>span/DAY_MS,
        "w"|"ww"=>span/(7*DAY_MS),
        "h"=>span/3_600_000,
        "n"=>span/60_000,
        "s"=>span/1000,
        _=>script_error(5,"unsupported date interval"),
    }
}
fn date_part(interval: &str,d: BasicDate) -> i64 {
    let (y,m,day,h,min,s,_)=d.parts();
    let jan1=BasicDate::days_before_year(y);
    let ordinal=d.0/DAY_MS-jan1;
    match interval {
        "yyyy"=>y,"q"=>(m-1)/3+1,"m"=>m,"y"=>ordinal+1,"d"=>day,
        "w"=>weekday(d,1),
        // XPscript DatePart uses Sunday/FirstDay, not ISO week numbering.
        "ww"=>(ordinal+(jan1+1).rem_euclid(7))/7+1,
        "h"=>h,"n"=>min,"s"=>s,
        _=>script_error(5,"unsupported date interval"),
    }
}
fn calendar_builtin(name:&str,args:&[V])->V {
    const DAYS:[&str;7]=["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
    const MONTHS:[&str;12]=["January","February","March","April","May","June","July","August","September","October","November","December"];
    match name {
        "timer"=>V::Double((local_now().0%DAY_MS) as f64/1000.0),
        "week"|"weekofyear"=>V::Integer(iso_week(date_value(&args[0])) as i32),
        "weekday"=>V::Integer(weekday(date_value(&args[0]),first_weekday(args.get(1))) as i32),
        "weekdayname"|"monthname"=>{
            let n=date_integer(&args[0]);
            let abbreviate=args.get(1).map(|v|matches!(coerce(T::Boolean,v.clone()),V::Bool(true))).unwrap_or(false);
            // shortcut: invariant English names until locale support is implemented.
            let value=if name=="weekdayname" {
                if !(1..=7).contains(&n){script_error(5,"weekday must be 1 through 7");}
                DAYS[((n+first_weekday(args.get(2))-2)%7) as usize]
            } else {
                if !(1..=12).contains(&n){script_error(5,"month must be 1 through 12");}
                MONTHS[(n-1) as usize]
            };
            V::Str(if abbreviate {value[..3].to_owned()}else{value.to_owned()})
        }
        "dateadd"=>V::Date(add_date(&text(&args[0]).to_ascii_lowercase(),&args[1],date_value(&args[2]))),
        "datediff"=>V::Long(diff_date(&text(&args[0]).to_ascii_lowercase(),date_value(&args[1]),date_value(&args[2]))),
        "datepart"=>V::Integer(date_part(&text(&args[0]).to_ascii_lowercase(),date_value(&args[1])) as i32),
        _=>unreachable!(),
    }
}
