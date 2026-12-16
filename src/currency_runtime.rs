// Decimal Currency storage, independent of the host floating-point format.
// The coefficient is bounded to 96 bits with up to 28 decimal places.
// shortcut: checked i128 intermediates can reject otherwise representable
// extreme products/ratios; replace with wider arithmetic for full CLR parity.
#[derive(Clone, Copy, Debug)]
struct Decimal { coefficient: i128, scale: u32 }
impl Decimal {
    const MAX: i128 = (1i128 << 96) - 1;
    const ZERO: Self = Self { coefficient: 0, scale: 0 };
    fn power(n: u32) -> i128 { 10i128.checked_pow(n).unwrap_or_else(||script_error(6,"Currency intermediate overflow")) }
    fn rounded(n: i128, d: i128) -> i128 {
        let q=n/d;
        let r=(n%d).abs();
        if r>d-r || (r==d-r && q%2!=0) { q+n.signum() } else { q }
    }
    fn fit(n: i128, scale: u32) -> Self {
        let mut cut=scale.saturating_sub(28);
        loop {
            let value=if cut>=39 {0} else {Self::rounded(n,Self::power(cut))};
            if value.unsigned_abs()<=Self::MAX as u128 {
                let mut result=Self {coefficient:value,scale:scale-cut};
                while result.scale>0 && result.coefficient%10==0 {result.coefficient/=10;result.scale-=1;}
                return result;
            }
            if cut>=scale{script_error(6,"Currency overflow");}
            cut+=1;
        }
    }
    fn parse(s: &str) -> Self {
        let s=s.trim();
        let (mantissa,exponent)=match s.find(['e','E']) {
            Some(i)=>(&s[..i],s[i+1..].parse::<i32>().unwrap_or_else(|_|script_error(13,"invalid Currency exponent"))),
            None=>(s,0),
        };
        let (negative,mantissa)=if let Some(v)=mantissa.strip_prefix('-'){(true,v)}
            else{(false,mantissa.strip_prefix('+').unwrap_or(mantissa))};
        let mut n=0i128;let mut scale=0i32;let mut point=false;let mut digits=0;
        for c in mantissa.bytes() {
            if c==b'.'&&!point {point=true;continue;}
            if !c.is_ascii_digit(){script_error(13,"invalid Currency");}
            n=n.checked_mul(10).and_then(|v|v.checked_add(i128::from(c-b'0'))).unwrap_or_else(||script_error(6,"Currency intermediate overflow"));
            digits+=1;
            if point {scale+=1;}
        }
        if digits==0{script_error(13,"invalid Currency");}
        scale=scale.checked_sub(exponent).unwrap_or_else(||script_error(6,"Currency exponent overflow"));
        if n==0 {return Self::ZERO;}
        if scale<0 {n=n.checked_mul(Self::power(scale.unsigned_abs())).unwrap_or_else(||script_error(6,"Currency overflow"));scale=0;}
        Self::fit(if negative{-n}else{n},scale as u32)
    }
    fn render(self) -> String {
        if self.scale==0 {return self.coefficient.to_string();}
        let digits=self.coefficient.unsigned_abs().to_string();
        let scale=self.scale as usize;
        let sign=if self.coefficient<0 {"-"} else {""};
        if digits.len()<=scale {format!("{sign}0.{}{digits}","0".repeat(scale-digits.len()))}
        else {let i=digits.len()-scale;format!("{sign}{}.{}",&digits[..i],&digits[i..])}
    }
    fn aligned(self, scale: u32) -> i128 {
        self.coefficient.checked_mul(Self::power(scale-self.scale)).unwrap_or_else(||script_error(6,"Currency intermediate overflow"))
    }
    fn calculate(self, op: &str, rhs: Self) -> Self {
        match op {
            "+"|"-" => {
                let scale=self.scale.max(rhs.scale);
                let a=self.aligned(scale);let b=rhs.aligned(scale);
                Self::fit(if op=="+" {a.checked_add(b)} else {a.checked_sub(b)}.unwrap_or_else(||script_error(6,"Currency intermediate overflow")),scale)
            }
            "*" => Self::fit(self.coefficient.checked_mul(rhs.coefficient).unwrap_or_else(||script_error(6,"Currency intermediate overflow")),self.scale+rhs.scale),
            "/" => {
                if rhs.coefficient==0{script_error(11,"Currency division by zero");}
                let negative=(self.coefficient<0)!=(rhs.coefficient<0);
                let scale=self.scale.max(rhs.scale);
                let a=self.aligned(scale).abs();let b=rhs.aligned(scale).abs();
                let mut q=a/b;let mut r=a%b;let mut places=0;
                if q>Self::MAX{script_error(6,"Currency overflow");}
                while r!=0 && places<28 {
                    let next=r.checked_mul(10).unwrap_or_else(||script_error(6,"Currency intermediate overflow"));
                    let Some(candidate)=q.checked_mul(10).and_then(|v|v.checked_add(next/b)) else {break;};
                    if candidate>Self::MAX {break;}
                    q=candidate;r=next%b;places+=1;
                }
                if r>b-r || (r==b-r&&q%2!=0) {q+=1;}
                Self::fit(if negative{-q}else{q},places)
            }
            _=>unreachable!("unsupported Currency operator"),
        }
    }
}
fn decimal(v: &V) -> Decimal {
    match v {
        V::Currency(d)=>*d,
        V::Null=>script_error(13,"cannot convert Null to Currency"),
        V::Date(_)=>script_error(13,"cannot convert Date to Currency"),
        V::Empty=>Decimal::ZERO,
        V::Bool(b)=>Decimal::fit(if *b {1} else {0},0),
        _=>Decimal::parse(&text(v)),
    }
}
fn currency_unary(op: &str,v: V) -> V {
    if matches!(&v,V::Null) {return V::Null;}
    let mut d=decimal(&v);
    if op=="-" {d.coefficient=-d.coefficient;}
    V::Currency(d)
}
fn currency_binary(op: &str,a: V,b: V) -> V {
    if matches!(&a,V::Null)||matches!(&b,V::Null) {return V::Null;}
    V::Currency(decimal(&a).calculate(op,decimal(&b)))
}
