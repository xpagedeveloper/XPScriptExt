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
        assert!(total>=Self::days_before_year(100)*DAY_MS,"Date outside OLE Automation range");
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
        V::Null=>panic!("cannot convert Null to Date"),
        V::Str(s)=> {
            if let Ok(n)=s.trim().parse::<f64>() {BasicDate::from_oa(n).expect("invalid OLE Automation Date")}
            else{BasicDate::parse(s).expect("invalid Date")}
        }
        V::Bool(b)=>BasicDate::from_oa(if *b {1.0}else{0.0}).unwrap(),
        _=>BasicDate::from_oa(number(v)).expect("invalid OLE Automation Date"),
    }
}
fn is_date(v:&V)->bool {
    match v {V::Date(_)=>true,V::Str(s)=>BasicDate::parse(s).is_some(),_=>false}
}
