// Dates, date-times, period expressions (times.cc), glibc-style strptime/strftime, TZ handling.
use std::cell::{Cell, RefCell};

pub type Res<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date(pub i32); // days since 1970-01-01

pub fn days_from_civil(y: i32, m: u32, d: u32) -> i32 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i32;
    let mp = (m as i32 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn civil_from_days(z: i32) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
    }
}

impl Date {
    pub fn new(y: i32, m: u32, d: u32) -> Date {
        Date(days_from_civil(y, m, d))
    }
    /// boost::gregorian::date(y, m, d): range checks as the original library throws them.
    pub fn checked(y: i32, m: u32, d: u32) -> Res<Date> {
        if !(1..=31).contains(&d) {
            return Err("Day of month value is out of range 1..31".into());
        }
        if !(1..=12).contains(&m) {
            return Err("Month number is out of range 1..12".into());
        }
        if !(1400..=9999).contains(&y) {
            return Err("Year is out of valid range: 1400..9999".into());
        }
        if d > days_in_month(y, m) {
            return Err("Day of month is not valid for year".into());
        }
        Ok(Date::new(y, m, d))
    }
    pub fn ymd(&self) -> (i32, u32, u32) {
        civil_from_days(self.0)
    }
    pub fn year(&self) -> i32 {
        self.ymd().0
    }
    pub fn month(&self) -> u32 {
        self.ymd().1
    }
    pub fn day(&self) -> u32 {
        self.ymd().2
    }
    // 0 = Sunday
    pub fn dow(&self) -> u32 {
        (((self.0 % 7) + 7 + 4) % 7) as u32
    }
    pub fn add_days(&self, n: i32) -> Date {
        Date(self.0 + n)
    }
    /// boost `date + months(n)`: a date on the last day of its month stays on the last day.
    pub fn add_months(&self, n: i32) -> Date {
        let (y, m, d) = self.ymd();
        let last = d == days_in_month(y, m);
        let total = y * 12 + (m as i32 - 1) + n;
        let ny = total.div_euclid(12);
        let nm = (total.rem_euclid(12) + 1) as u32;
        let dim = days_in_month(ny, nm);
        let nd = if last { dim } else { d.min(dim) };
        Date::new(ny, nm, nd)
    }
    pub fn add_years(&self, n: i32) -> Date {
        self.add_months(n * 12)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateTime {
    pub date: Date,
    pub secs: i32,
}

thread_local! {
    pub static EPOCH: RefCell<Option<DateTime>> = RefCell::new(None);
    pub static YEAR_DIRECTIVE: RefCell<Option<i32>> = RefCell::new(None);
    pub static START_OF_WEEK: RefCell<u32> = RefCell::new(0);
    pub static DAY_OF_PERIOD: RefCell<i32> = RefCell::new(0);
    static INPUT_FORMATS: RefCell<Vec<String>> = RefCell::new(Vec::new());
    static CONVERT_SEPARATORS: Cell<bool> = Cell::new(true);
    static DATE_FORMAT: RefCell<Option<String>> = RefCell::new(None);
    static DATETIME_FORMAT: RefCell<Option<String>> = RefCell::new(None);
    static TZ_CACHE: RefCell<Option<std::rc::Rc<TzInfo>>> = RefCell::new(None);
}

// ---------------------------------------------------------------------------------------------
// Time zone (TZ environment variable, TZif files, POSIX rules)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum RuleDay {
    M(i32, i32, i32), // month, week, weekday
    J(i32),           // 1..365, no leap day
    N(i32),           // 0..365
}

#[derive(Clone, Debug)]
struct PosixRule {
    std_off: i32, // seconds east of UTC
    dst: Option<(i32, RuleDay, i32, RuleDay, i32)>, // dst_off, start, start_time, end, end_time
}

#[derive(Clone, Debug, Default)]
struct TzInfo {
    trans: Vec<i64>,
    idx: Vec<usize>,
    types: Vec<(i32, bool)>,
    rule: Option<PosixRule>,
}

fn rd_u32(b: &[u8], p: usize) -> Option<u32> {
    let s = b.get(p..p + 4)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}
fn rd_i64(b: &[u8], p: usize) -> Option<i64> {
    let s = b.get(p..p + 8)?;
    let mut a = [0u8; 8];
    a.copy_from_slice(s);
    Some(i64::from_be_bytes(a))
}

fn parse_tzif(b: &[u8]) -> Option<TzInfo> {
    if b.len() < 44 || &b[0..4] != b"TZif" {
        return None;
    }
    let ver = b[4];
    let hdr = |p: usize| -> Option<[usize; 6]> {
        Some([
            rd_u32(b, p + 20)? as usize,
            rd_u32(b, p + 24)? as usize,
            rd_u32(b, p + 28)? as usize,
            rd_u32(b, p + 32)? as usize,
            rd_u32(b, p + 36)? as usize,
            rd_u32(b, p + 40)? as usize,
        ])
    };
    let [isutc, isstd, leap, timecnt, typecnt, charcnt] = hdr(0)?;
    let v1len = timecnt * 4 + timecnt + typecnt * 6 + charcnt + leap * 8 + isstd + isutc;
    let (base, tsz, counts) = if ver >= b'2' {
        let p2 = 44 + v1len;
        if b.get(p2..p2 + 4)? != b"TZif" {
            return None;
        }
        (p2 + 44, 8usize, hdr(p2)?)
    } else {
        (44usize, 4usize, [isutc, isstd, leap, timecnt, typecnt, charcnt])
    };
    let [isutc, isstd, leap, timecnt, typecnt, charcnt] = counts;
    let mut info = TzInfo::default();
    let mut p = base;
    for _ in 0..timecnt {
        let t = if tsz == 8 { rd_i64(b, p)? } else { rd_u32(b, p)? as i32 as i64 };
        info.trans.push(t);
        p += tsz;
    }
    for _ in 0..timecnt {
        info.idx.push(*b.get(p)? as usize);
        p += 1;
    }
    for _ in 0..typecnt {
        let off = rd_u32(b, p)? as i32;
        let dst = *b.get(p + 4)? != 0;
        info.types.push((off, dst));
        p += 6;
    }
    p += charcnt + leap * (tsz + 4) + isstd + isutc;
    if tsz == 8 && b.get(p) == Some(&b'\n') {
        if let Some(end) = b[p + 1..].iter().position(|&c| c == b'\n') {
            if let Ok(s) = std::str::from_utf8(&b[p + 1..p + 1 + end]) {
                info.rule = parse_posix_tz(s);
            }
        }
    }
    if info.types.is_empty() {
        return None;
    }
    Some(info)
}

fn parse_posix_tz(s: &str) -> Option<PosixRule> {
    let b = s.as_bytes();
    let mut i = 0usize;
    fn name(b: &[u8], i: &mut usize) -> Option<()> {
        if *i < b.len() && b[*i] == b'<' {
            while *i < b.len() && b[*i] != b'>' {
                *i += 1;
            }
            if *i >= b.len() {
                return None;
            }
            *i += 1;
            return Some(());
        }
        let st = *i;
        while *i < b.len() && b[*i].is_ascii_alphabetic() {
            *i += 1;
        }
        if *i - st < 3 {
            return None;
        }
        Some(())
    }
    fn hms(b: &[u8], i: &mut usize) -> Option<i32> {
        let mut sign = 1;
        if *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
            if b[*i] == b'-' {
                sign = -1;
            }
            *i += 1;
        }
        let mut parts = [0i32; 3];
        let mut n = 0;
        loop {
            let st = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == st {
                return None;
            }
            parts[n] = std::str::from_utf8(&b[st..*i]).ok()?.parse().ok()?;
            n += 1;
            if n < 3 && *i < b.len() && b[*i] == b':' {
                *i += 1;
            } else {
                break;
            }
        }
        Some(sign * (parts[0] * 3600 + parts[1] * 60 + parts[2]))
    }
    fn rule_day(b: &[u8], i: &mut usize) -> Option<RuleDay> {
        let num = |i: &mut usize| -> Option<i32> {
            let st = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == st {
                return None;
            }
            std::str::from_utf8(&b[st..*i]).ok()?.parse().ok()
        };
        if *i < b.len() && b[*i] == b'M' {
            *i += 1;
            let m = num(i)?;
            if *i >= b.len() || b[*i] != b'.' {
                return None;
            }
            *i += 1;
            let w = num(i)?;
            if *i >= b.len() || b[*i] != b'.' {
                return None;
            }
            *i += 1;
            let d = num(i)?;
            Some(RuleDay::M(m, w, d))
        } else if *i < b.len() && b[*i] == b'J' {
            *i += 1;
            Some(RuleDay::J(num(i)?))
        } else {
            Some(RuleDay::N(num(i)?))
        }
    }
    name(b, &mut i)?;
    let std_off = -hms(b, &mut i)?;
    if i >= b.len() {
        return Some(PosixRule { std_off, dst: None });
    }
    name(b, &mut i)?;
    let mut dst_off = std_off + 3600;
    if i < b.len() && b[i] != b',' {
        dst_off = -hms(b, &mut i)?;
    }
    let (sd, st, ed, et);
    if i < b.len() && b[i] == b',' {
        i += 1;
        sd = rule_day(b, &mut i)?;
        st = if i < b.len() && b[i] == b'/' {
            i += 1;
            hms(b, &mut i)?
        } else {
            7200
        };
        if i >= b.len() || b[i] != b',' {
            return None;
        }
        i += 1;
        ed = rule_day(b, &mut i)?;
        et = if i < b.len() && b[i] == b'/' {
            i += 1;
            hms(b, &mut i)?
        } else {
            7200
        };
    } else {
        sd = RuleDay::M(3, 2, 0);
        st = 7200;
        ed = RuleDay::M(11, 1, 0);
        et = 7200;
    }
    Some(PosixRule { std_off, dst: Some((dst_off, sd, st, ed, et)) })
}

fn rule_day_to_days(r: &RuleDay, y: i32) -> i32 {
    match r {
        RuleDay::J(n) => {
            let mut d = Date::new(y, 1, 1).0 + n - 1;
            if is_leap(y) && *n >= 60 {
                d += 1;
            }
            d
        }
        RuleDay::N(n) => Date::new(y, 1, 1).0 + n,
        RuleDay::M(m, w, d) => {
            let first = Date::new(y, *m as u32, 1);
            let fdow = first.dow() as i32;
            let mut day = 1 + (d - fdow).rem_euclid(7) + (w - 1) * 7;
            let dim = days_in_month(y, *m as u32) as i32;
            while day > dim {
                day -= 7;
            }
            first.0 + day - 1
        }
    }
}

impl PosixRule {
    fn offset_at(&self, t: i64) -> i32 {
        match &self.dst {
            None => self.std_off,
            Some((dst_off, sd, st, ed, et)) => {
                let y = Date(((t + self.std_off as i64).div_euclid(86400)) as i32).year();
                let start = rule_day_to_days(sd, y) as i64 * 86400 + *st as i64 - self.std_off as i64;
                let end = rule_day_to_days(ed, y) as i64 * 86400 + *et as i64 - *dst_off as i64;
                let is_dst = if start < end { t >= start && t < end } else { t >= start || t < end };
                if is_dst {
                    *dst_off
                } else {
                    self.std_off
                }
            }
        }
    }
}

impl TzInfo {
    fn offset_at(&self, t: i64) -> i32 {
        if self.trans.is_empty() {
            if let Some(r) = &self.rule {
                return r.offset_at(t);
            }
            return self.types.first().map(|x| x.0).unwrap_or(0);
        }
        if t < self.trans[0] {
            // the first standard-time type
            let ty = self.types.iter().find(|x| !x.1).or(self.types.first());
            return ty.map(|x| x.0).unwrap_or(0);
        }
        if t >= *self.trans.last().unwrap_or(&0) {
            if let Some(r) = &self.rule {
                return r.offset_at(t);
            }
        }
        let pos = match self.trans.binary_search(&t) {
            Ok(p) => p,
            Err(p) => p - 1,
        };
        let ti = self.idx.get(pos).copied().unwrap_or(0);
        self.types.get(ti).map(|x| x.0).unwrap_or(0)
    }
}

fn load_tz() -> TzInfo {
    let utc = TzInfo { trans: vec![], idx: vec![], types: vec![(0, false)], rule: None };
    match std::env::var("TZ") {
        Ok(tz) => {
            if tz.is_empty() {
                return utc;
            }
            let name = tz.strip_prefix(':').unwrap_or(&tz);
            let path = if name.starts_with('/') { name.to_string() } else { format!("/usr/share/zoneinfo/{}", name) };
            if let Ok(bytes) = std::fs::read(&path) {
                if let Some(i) = parse_tzif(&bytes) {
                    return i;
                }
            }
            if let Some(r) = parse_posix_tz(name) {
                return TzInfo { trans: vec![], idx: vec![], types: vec![(r.std_off, false)], rule: Some(r) };
            }
            utc
        }
        Err(_) => {
            if let Ok(bytes) = std::fs::read("/etc/localtime") {
                if let Some(i) = parse_tzif(&bytes) {
                    return i;
                }
            }
            utc
        }
    }
}

fn tz() -> std::rc::Rc<TzInfo> {
    TZ_CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = Some(std::rc::Rc::new(load_tz()));
        }
        c.as_ref().map(|x| x.clone()).unwrap_or_else(|| std::rc::Rc::new(TzInfo::default()))
    })
}

/// Local wall-clock seconds (as if UTC) -> UTC seconds, like mktime with tm_isdst = -1.
fn local_to_utc(local: i64) -> i64 {
    let z = tz();
    let o0 = z.offset_at(local) as i64;
    let t1 = local - o0;
    let o1 = z.offset_at(t1) as i64;
    if o1 == o0 {
        t1
    } else {
        local - o1
    }
}

/// `std::mktime` of local midnight on `d`.
pub fn mktime_date(d: Date) -> i64 {
    local_to_utc(d.0 as i64 * 86400)
}

pub fn real_now() -> DateTime {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let local = t + tz().offset_at(t) as i64;
    DateTime { date: Date((local.div_euclid(86400)) as i32), secs: local.rem_euclid(86400) as i32 }
}
pub fn current_time() -> DateTime {
    EPOCH.with(|e| e.borrow().unwrap_or_else(real_now))
}
pub fn current_date() -> Date {
    current_time().date
}
pub fn today() -> Date {
    EPOCH.with(|e| e.borrow().map(|x| x.date)).unwrap_or_else(|| real_now().date)
}

// ---------------------------------------------------------------------------------------------
// Global settings
// ---------------------------------------------------------------------------------------------

/// --input-date-format: the new format is tried before all others; separators are no longer normalized.
pub fn set_input_date_format(fmt: &str) {
    INPUT_FORMATS.with(|f| f.borrow_mut().insert(0, fmt.to_string()));
    CONVERT_SEPARATORS.with(|c| c.set(false));
}
pub fn set_date_format(fmt: &str) {
    DATE_FORMAT.with(|f| *f.borrow_mut() = Some(fmt.to_string()));
}
pub fn set_datetime_format(fmt: &str) {
    DATETIME_FORMAT.with(|f| *f.borrow_mut() = Some(fmt.to_string()));
}
pub fn date_format_is_set() -> bool {
    DATE_FORMAT.with(|f| f.borrow().is_some())
}
pub fn datetime_format_is_set() -> bool {
    DATETIME_FORMAT.with(|f| f.borrow().is_some())
}
/// --start-of-week: ignored when the name is not a weekday.
pub fn set_start_of_week(s: &str) {
    if let Some(w) = string_to_day_of_week(s) {
        START_OF_WEEK.with(|v| *v.borrow_mut() = w);
    }
}
/// --period-shift uses std::stoi.
pub fn set_period_shift(s: &str) -> Res<()> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || (9..=13).contains(&b[i])) {
        i += 1;
    }
    let st = i;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == ds {
        return Err("stoi".into());
    }
    match s[st..i].parse::<i32>() {
        Ok(v) => {
            DAY_OF_PERIOD.with(|d| *d.borrow_mut() = v);
            Ok(())
        }
        Err(_) => Err("stoi".into()),
    }
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_FULL: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const DAYS_FULL: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

pub fn string_to_day_of_week(s: &str) -> Option<u32> {
    for i in 0..7 {
        if s == DAYS[i].to_lowercase() || s == DAYS_FULL[i].to_lowercase() || s == format!("{}", i) {
            return Some(i as u32);
        }
    }
    None
}
pub fn string_to_month_of_year(s: &str) -> Option<u32> {
    for i in 0..12 {
        if s == MONTHS[i].to_lowercase() || s == MONTHS_FULL[i].to_lowercase() || s == format!("{}", i) {
            return Some(i as u32 + 1);
        }
    }
    None
}
pub fn string_to_relative_date(s: &str) -> Option<Date> {
    let base = current_date();
    match s {
        "today" | "tday" => Some(base),
        "yesterday" | "yday" => Some(base.add_days(-1)),
        "tomorrow" | "tmrw" => Some(base.add_days(1)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// strftime (glibc, C locale)
// ---------------------------------------------------------------------------------------------

struct Tm {
    year: i32, // full year
    mon: u32,  // 1..12
    mday: u32,
    hour: i32,
    min: i32,
    sec: i32,
    wday: u32,
    yday: i32, // 0-based
}

fn tm_of(d: Date, secs: i32) -> Tm {
    let (y, m, dd) = d.ymd();
    Tm {
        year: y,
        mon: m,
        mday: dd,
        hour: secs / 3600,
        min: (secs / 60) % 60,
        sec: secs % 60,
        wday: d.dow(),
        yday: d.0 - Date::new(y, 1, 1).0,
    }
}

fn iso_week(tm: &Tm) -> (i32, i32) {
    // (iso year, iso week)
    let wd = (tm.wday as i32 + 6) % 7; // Monday = 0
    let mut year = tm.year;
    let mut week = (tm.yday - wd + 10) / 7;
    if week < 1 {
        year -= 1;
        let dec31 = Date::new(year, 12, 31);
        let t2 = tm_of(dec31, 0);
        let wd2 = (t2.wday as i32 + 6) % 7;
        week = (t2.yday - wd2 + 10) / 7;
    } else if week == 53 {
        let ylen = if is_leap(year) { 366 } else { 365 };
        if tm.yday - wd + 3 >= ylen {
            // belongs to week 1 of next year
            week = 1;
            year += 1;
        }
    }
    (year, week)
}

/// Output buffer of std::strftime(buf, 127, ...): an element that does not fit ends the output.
struct Lim {
    buf: Vec<u8>,
    full: bool,
}

impl Lim {
    fn extend_from_slice(&mut self, b: &[u8]) {
        if self.full || self.buf.len() + b.len() > 126 {
            self.full = true;
        } else {
            self.buf.extend_from_slice(b);
        }
    }
    fn push(&mut self, b: u8) {
        self.extend_from_slice(&[b]);
    }
}

fn strftime_tm(fmt: &str, tm: &Tm) -> String {
    let f = fmt.as_bytes();
    let mut out = Lim { buf: Vec::new(), full: false };
    let mut i = 0;
    while i < f.len() && !out.full {
        if f[i] != b'%' {
            out.push(f[i]);
            i += 1;
            continue;
        }
        let spec_start = i;
        i += 1;
        let mut pad: u8 = 0; // 0 none, '_' '-' '0'
        let mut upper = false;
        let mut swap = false;
        while i < f.len() {
            match f[i] {
                b'_' | b'-' | b'0' => pad = f[i],
                b'^' => upper = true,
                b'#' => swap = true,
                _ => break,
            }
            i += 1;
        }
        let mut width: usize = 0;
        let mut have_width = false;
        while i < f.len() && f[i].is_ascii_digit() {
            width = width.saturating_mul(10).saturating_add((f[i] - b'0') as usize);
            have_width = true;
            i += 1;
        }
        let _ = have_width;
        let mut modifier = 0u8;
        if i < f.len() && (f[i] == b'E' || f[i] == b'O') {
            modifier = f[i];
            i += 1;
        }
        if i >= f.len() {
            out.extend_from_slice(&f[spec_start..]);
            break;
        }
        let c = f[i];
        i += 1;
        let ok_mod = match modifier {
            b'E' => matches!(c, b'c' | b'C' | b'x' | b'X' | b'y' | b'Y'),
            b'O' => matches!(c, b'd' | b'e' | b'H' | b'I' | b'm' | b'M' | b'S' | b'u' | b'U' | b'V' | b'w' | b'W' | b'y'),
            _ => true,
        };
        // numbers: (value, digits, default pad)
        let mut number: Option<(i64, usize, u8)> = None;
        let mut text: Option<String> = None;
        let mut case_swap_kind = 0; // 1 = upper by '#', 2 = lower by '#'
        if !ok_mod {
            out.extend_from_slice(&f[spec_start..i]);
            continue;
        }
        let h12 = {
            let h = tm.hour % 12;
            if h == 0 {
                12
            } else {
                h
            }
        };
        match c {
            b'%' => text = Some("%".into()),
            b'a' => {
                text = Some(DAYS[tm.wday as usize].into());
                case_swap_kind = 1;
            }
            b'A' => {
                text = Some(DAYS_FULL[tm.wday as usize].into());
                case_swap_kind = 1;
            }
            b'b' | b'h' => {
                text = Some(MONTHS[(tm.mon - 1) as usize].into());
                case_swap_kind = 1;
            }
            b'B' => {
                text = Some(MONTHS_FULL[(tm.mon - 1) as usize].into());
                case_swap_kind = 1;
            }
            b'c' => text = Some(strftime_tm("%a %b %e %H:%M:%S %Y", tm)),
            b'C' => number = Some((tm.year.div_euclid(100) as i64, 2, b'0')),
            b'd' => number = Some((tm.mday as i64, 2, b'0')),
            b'D' => text = Some(strftime_tm("%m/%d/%y", tm)),
            b'e' => number = Some((tm.mday as i64, 2, b'_')),
            b'F' => text = Some(strftime_tm("%Y-%m-%d", tm)),
            b'g' => number = Some((iso_week(tm).0.rem_euclid(100) as i64, 2, b'0')),
            b'G' => number = Some((iso_week(tm).0 as i64, 1, b'0')),
            b'H' => number = Some((tm.hour as i64, 2, b'0')),
            b'I' => number = Some((h12 as i64, 2, b'0')),
            b'j' => number = Some(((tm.yday + 1) as i64, 3, b'0')),
            b'k' => number = Some((tm.hour as i64, 2, b'_')),
            b'l' => number = Some((h12 as i64, 2, b'_')),
            b'm' => number = Some((tm.mon as i64, 2, b'0')),
            b'M' => number = Some((tm.min as i64, 2, b'0')),
            b'n' => text = Some("\n".into()),
            b'p' => {
                text = Some(if tm.hour >= 12 { "PM" } else { "AM" }.into());
                case_swap_kind = 2;
            }
            b'P' => text = Some(if tm.hour >= 12 { "pm" } else { "am" }.into()),
            b'r' => text = Some(strftime_tm("%I:%M:%S %p", tm)),
            b'R' => text = Some(strftime_tm("%H:%M", tm)),
            b's' => {
                let local = Date::new(tm.year, tm.mon, tm.mday).0 as i64 * 86400 + tm.hour as i64 * 3600 + tm.min as i64 * 60 + tm.sec as i64;
                text = Some(format!("{}", local_to_utc(local)));
            }
            b'S' => number = Some((tm.sec as i64, 2, b'0')),
            b't' => text = Some("\t".into()),
            b'T' => text = Some(strftime_tm("%H:%M:%S", tm)),
            b'u' => number = Some((if tm.wday == 0 { 7 } else { tm.wday } as i64, 1, b'0')),
            b'U' => number = Some((((tm.yday + 7 - tm.wday as i32) / 7) as i64, 2, b'0')),
            b'V' => number = Some((iso_week(tm).1 as i64, 2, b'0')),
            b'w' => number = Some((tm.wday as i64, 1, b'0')),
            b'W' => number = Some((((tm.yday + 7 - (tm.wday as i32 + 6) % 7) / 7) as i64, 2, b'0')),
            b'x' => text = Some(strftime_tm("%m/%d/%y", tm)),
            b'X' => text = Some(strftime_tm("%H:%M:%S", tm)),
            b'y' => number = Some((tm.year.rem_euclid(100) as i64, 2, b'0')),
            b'Y' => number = Some((tm.year as i64, 1, b'0')),
            b'z' | b'Z' => text = Some(String::new()),
            _ => {
                out.extend_from_slice(&f[spec_start..i]);
                continue;
            }
        }
        if let Some((v, digits, defpad)) = number {
            let neg = v < 0;
            let mut s = format!("{}", v.unsigned_abs());
            let p = if pad == 0 { defpad } else { pad };
            if p == b'-' {
                if neg {
                    s.insert(0, '-');
                }
                while s.len() < width {
                    s.insert(0, ' ');
                }
                out.extend_from_slice(s.as_bytes());
                continue;
            }
            if p != b'-' {
                let target = digits.max(width.saturating_sub(if neg { 1 } else { 0 }));
                let padc = if p == b'_' { ' ' } else { '0' };
                if p == b'_' {
                    // spaces go before the sign
                    let mut t = String::new();
                    if neg {
                        s = format!("-{}", s);
                    }
                    while t.len() + s.len() < target.max(width) {
                        t.push(' ');
                    }
                    t.push_str(&s);
                    out.extend_from_slice(t.as_bytes());
                    continue;
                }
                while s.len() < target {
                    s.insert(0, padc);
                }
            }
            if neg {
                s.insert(0, '-');
            }
            out.extend_from_slice(s.as_bytes());
            continue;
        }
        if let Some(mut s) = text {
            if upper || (swap && case_swap_kind == 1) {
                s = s.to_uppercase();
            } else if swap && case_swap_kind == 2 {
                s = s.to_lowercase();
            }
            if s.len() < width {
                let padc = if pad == b'0' { '0' } else { ' ' };
                let mut t = String::new();
                for _ in 0..(width - s.len()) {
                    t.push(padc);
                }
                t.push_str(&s);
                s = t;
            }
            out.extend_from_slice(s.as_bytes());
        }
    }
    String::from_utf8_lossy(&out.buf).into_owned()
}

/// std::strftime into a 127 byte buffer.
pub fn strftime(fmt: &str, d: Date, secs: i32) -> String {
    strftime_tm(fmt, &tm_of(d, secs))
}

fn written_date_format() -> String {
    DATE_FORMAT.with(|f| f.borrow().clone()).unwrap_or_else(|| "%Y/%m/%d".to_string())
}
fn written_datetime_format() -> String {
    DATETIME_FORMAT.with(|f| f.borrow().clone()).unwrap_or_else(|| "%Y/%m/%d %H:%M:%S".to_string())
}
pub fn format_date_written(d: Date) -> String {
    strftime(&written_date_format(), d, 0)
}
pub fn format_datetime_written(t: DateTime) -> String {
    strftime(&written_datetime_format(), t.date, t.secs)
}
/// FMT_PRINTED: "%y-%b-%d" unless --date-format was given.
pub fn format_date_printed(d: Date) -> String {
    let f = DATE_FORMAT.with(|f| f.borrow().clone()).unwrap_or_else(|| "%y-%b-%d".to_string());
    strftime(&f, d, 0)
}
pub fn format_datetime_printed(t: DateTime) -> String {
    let f = DATETIME_FORMAT.with(|f| f.borrow().clone()).unwrap_or_else(|| "%y-%b-%d %H:%M:%S".to_string());
    strftime(&f, t.date, t.secs)
}

// ---------------------------------------------------------------------------------------------
// strptime (glibc, C locale)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct PTm {
    year: i32, // tm_year (years since 1900)
    mon: i32,  // tm_mon
    mday: i32,
    hour: i32,
    min: i32,
    sec: i32,
    yday: i32,
    have_mon: bool,
    have_mday: bool,
    have_yday: bool,
    have_i: bool,
    is_pm: bool,
    century: i32,
    want_century: bool,
}

impl PTm {
    fn zero() -> PTm {
        PTm {
            year: 0,
            mon: 0,
            mday: 0,
            hour: 0,
            min: 0,
            sec: 0,
            yday: 0,
            have_mon: false,
            have_mday: false,
            have_yday: false,
            have_i: false,
            is_pm: false,
            century: -1,
            want_century: false,
        }
    }
}

fn is_space(c: u8) -> bool {
    c == b' ' || (9..=13).contains(&c)
}

fn get_number(s: &[u8], rp: &mut usize, from: i32, to: i32, n: i32) -> Option<i32> {
    while *rp < s.len() && is_space(s[*rp]) {
        *rp += 1;
    }
    if *rp >= s.len() || !s[*rp].is_ascii_digit() {
        return None;
    }
    let mut val: i32 = 0;
    let mut left = n;
    loop {
        val = val * 10 + (s[*rp] - b'0') as i32;
        *rp += 1;
        left -= 1;
        if !(left > 0 && val * 10 <= to && *rp < s.len() && s[*rp].is_ascii_digit()) {
            break;
        }
    }
    if val < from || val > to {
        return None;
    }
    Some(val)
}

fn match_name(s: &[u8], rp: &mut usize, name: &str) -> bool {
    let nb = name.as_bytes();
    if *rp + nb.len() <= s.len() && s[*rp..*rp + nb.len()].eq_ignore_ascii_case(nb) {
        *rp += nb.len();
        true
    } else {
        false
    }
}

const MON_YDAY: [[i32; 13]; 2] = [
    [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365],
    [0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335, 366],
];

fn strptime_rec(s: &[u8], mut rp: usize, fmt: &[u8], tm: &mut PTm) -> Option<usize> {
    let mut fp = 0usize;
    while fp < fmt.len() {
        let fc = fmt[fp];
        if is_space(fc) {
            while rp < s.len() && is_space(s[rp]) {
                rp += 1;
            }
            fp += 1;
            continue;
        }
        if fc != b'%' {
            if rp >= s.len() || s[rp] != fc {
                return None;
            }
            rp += 1;
            fp += 1;
            continue;
        }
        fp += 1;
        // flags and modifiers are accepted and ignored
        while fp < fmt.len() && matches!(fmt[fp], b'-' | b'_' | b'0' | b'^' | b'#') {
            fp += 1;
        }
        while fp < fmt.len() && fmt[fp].is_ascii_digit() {
            fp += 1;
        }
        if fp < fmt.len() && (fmt[fp] == b'E' || fmt[fp] == b'O') {
            fp += 1;
        }
        if fp >= fmt.len() {
            return None;
        }
        let c = fmt[fp];
        fp += 1;
        match c {
            b'%' => {
                if rp >= s.len() || s[rp] != b'%' {
                    return None;
                }
                rp += 1;
            }
            b'a' | b'A' => {
                let mut found = false;
                for cnt in 0..7 {
                    if match_name(s, &mut rp, DAYS_FULL[cnt]) || match_name(s, &mut rp, DAYS[cnt]) {
                        found = true;
                        break;
                    }
                }
                if !found {
                    return None;
                }
            }
            b'b' | b'B' | b'h' => {
                let mut found = false;
                for cnt in 0..12 {
                    if match_name(s, &mut rp, MONTHS_FULL[cnt]) || match_name(s, &mut rp, MONTHS[cnt]) {
                        tm.mon = cnt as i32;
                        tm.have_mon = true;
                        found = true;
                        break;
                    }
                }
                if !found {
                    return None;
                }
            }
            b'c' => rp = strptime_rec(s, rp, b"%a %b %e %H:%M:%S %Y", tm)?,
            b'C' => {
                tm.century = get_number(s, &mut rp, 0, 99, 2)?;
            }
            b'd' | b'e' => {
                tm.mday = get_number(s, &mut rp, 1, 31, 2)?;
                tm.have_mday = true;
            }
            b'F' => rp = strptime_rec(s, rp, b"%Y-%m-%d", tm)?,
            b'D' | b'x' => rp = strptime_rec(s, rp, b"%m/%d/%y", tm)?,
            b'k' | b'H' => {
                tm.hour = get_number(s, &mut rp, 0, 23, 2)?;
                tm.have_i = false;
            }
            b'l' | b'I' => {
                tm.hour = get_number(s, &mut rp, 1, 12, 2)? % 12;
                tm.have_i = true;
            }
            b'j' => {
                tm.yday = get_number(s, &mut rp, 1, 366, 3)? - 1;
                tm.have_yday = true;
            }
            b'm' => {
                tm.mon = get_number(s, &mut rp, 1, 12, 2)? - 1;
                tm.have_mon = true;
            }
            b'M' => tm.min = get_number(s, &mut rp, 0, 59, 2)?,
            b'n' | b't' => {
                while rp < s.len() && is_space(s[rp]) {
                    rp += 1;
                }
            }
            b'p' | b'P' => {
                if match_name(s, &mut rp, "AM") {
                    tm.is_pm = false;
                } else if match_name(s, &mut rp, "PM") {
                    tm.is_pm = true;
                } else {
                    return None;
                }
            }
            b'r' => rp = strptime_rec(s, rp, b"%I:%M:%S %p", tm)?,
            b'R' => rp = strptime_rec(s, rp, b"%H:%M", tm)?,
            b'S' => tm.sec = get_number(s, &mut rp, 0, 61, 2)?,
            b'T' | b'X' => rp = strptime_rec(s, rp, b"%H:%M:%S", tm)?,
            b'u' => {
                get_number(s, &mut rp, 1, 7, 1)?;
            }
            b'w' => {
                get_number(s, &mut rp, 0, 6, 1)?;
            }
            b'g' => {
                get_number(s, &mut rp, 0, 99, 2)?;
            }
            b'G' => {
                if rp >= s.len() || !s[rp].is_ascii_digit() {
                    return None;
                }
                while rp < s.len() && s[rp].is_ascii_digit() {
                    rp += 1;
                }
            }
            b'U' | b'V' | b'W' => {
                get_number(s, &mut rp, 0, 53, 2)?;
            }
            b'y' => {
                let v = get_number(s, &mut rp, 0, 99, 2)?;
                tm.year = if v >= 69 { v } else { v + 100 };
                tm.want_century = true;
            }
            b'Y' => {
                tm.year = get_number(s, &mut rp, 0, 9999, 4)? - 1900;
                tm.want_century = false;
            }
            b'Z' => {
                while rp < s.len() && is_space(s[rp]) {
                    rp += 1;
                }
                while rp < s.len() && !is_space(s[rp]) {
                    rp += 1;
                }
            }
            b'z' => {
                while rp < s.len() && is_space(s[rp]) {
                    rp += 1;
                }
                if rp < s.len() && s[rp] == b'Z' {
                    rp += 1;
                } else {
                    if rp >= s.len() || (s[rp] != b'+' && s[rp] != b'-') {
                        return None;
                    }
                    rp += 1;
                    let mut n = 0;
                    while n < 4 && rp < s.len() && s[rp].is_ascii_digit() {
                        rp += 1;
                        n += 1;
                        if n == 2 && rp < s.len() && s[rp] == b':' {
                            rp += 1;
                        }
                    }
                    if n != 2 && n != 4 {
                        return None;
                    }
                }
            }
            _ => return None,
        }
    }
    Some(rp)
}

/// glibc strptime(): Some(()) when the whole format matched (trailing input is allowed).
fn strptime_c(input: &str, fmt: &str, tm: &mut PTm) -> bool {
    let rp = match strptime_rec(input.as_bytes(), 0, fmt.as_bytes(), tm) {
        Some(r) => r,
        None => return false,
    };
    let _ = rp;
    if tm.have_i && tm.is_pm {
        tm.hour += 12;
    }
    if tm.century != -1 {
        if tm.want_century {
            tm.year = tm.year % 100 + (tm.century - 19) * 100;
        } else {
            tm.year = (tm.century - 19) * 100;
        }
    }
    if tm.have_yday && !(tm.have_mon && tm.have_mday) {
        let leap = if is_leap(1900 + tm.year) { 1 } else { 0 };
        let mut t_mon = 0usize;
        while t_mon < 12 && MON_YDAY[leap][t_mon] < tm.yday + 1 {
            t_mon += 1;
        }
        if !tm.have_mon {
            tm.mon = t_mon as i32 - 1;
        }
        if !tm.have_mday {
            tm.mday = tm.yday - MON_YDAY[leap][t_mon.saturating_sub(1)] + 1;
        }
        tm.have_mon = true;
        tm.have_mday = true;
    }
    true
}

/// boost::gregorian::date_from_tm
fn date_from_tm(tm: &PTm) -> Res<Date> {
    Date::checked(tm.year + 1900, (tm.mon + 1).max(0) as u32, tm.mday.max(0) as u32)
}

// ---------------------------------------------------------------------------------------------
// Date parsing
// ---------------------------------------------------------------------------------------------

enum MErr {
    Date(String),  // date_error
    Other(String), // anything else the library throws
}

impl MErr {
    fn msg(self) -> String {
        match self {
            MErr::Date(s) | MErr::Other(s) => s,
        }
    }
}

fn icontains(h: &str, n: &str) -> bool {
    h.to_lowercase().contains(&n.to_lowercase())
}

/// (has_year, has_month, has_day) as date_traits_t derives them from the format text.
fn traits_of(fmt: &str) -> (bool, bool, bool) {
    (
        icontains(fmt, "%F") || icontains(fmt, "%y"),
        icontains(fmt, "%F") || icontains(fmt, "%m") || icontains(fmt, "%b"),
        icontains(fmt, "%F") || icontains(fmt, "%d"),
    )
}

fn readers() -> Vec<String> {
    let mut v: Vec<String> = INPUT_FORMATS.with(|f| f.borrow().clone());
    for b in ["%m/%d", "%Y/%m/%d", "%Y/%m", "%y/%m/%d", "%Y-%m-%d", "%m-%d"] {
        v.push(b.to_string());
    }
    v
}

fn year_default() -> i32 {
    YEAR_DIRECTIVE.with(|y| *y.borrow()).unwrap_or_else(|| current_date().year())
}

/// parse_date_mask_routine: Ok(None) is "not a date" for this format.
fn parse_mask_routine(date_str: &str, fmt: &str) -> Result<Option<(Date, (bool, bool, bool))>, MErr> {
    if date_str.len() >= 128 {
        return Err(MErr::Date(format!("Invalid date: {}", date_str)));
    }
    let convert = CONVERT_SEPARATORS.with(|c| c.get());
    let buf: String = if convert { date_str.chars().map(|c| if c == '.' || c == '-' { '/' } else { c }).collect() } else { date_str.to_string() };
    let mut tm = PTm::zero();
    tm.year = year_default() - 1900;
    tm.mday = 1;
    if !strptime_c(&buf, fmt, &mut tm) {
        return Ok(None);
    }
    let when = date_from_tm(&tm).map_err(MErr::Other)?;
    // round trip: the formatted date must equal the input (leading zeros are skipped)
    let when_str = strftime(fmt, when, 0);
    let p = when_str.as_bytes();
    let q = buf.as_bytes();
    let (mut a, mut b) = (0usize, 0usize);
    while a < p.len() && b < q.len() {
        if p[a] != q[b] && p[a] == b'0' {
            a += 1;
        }
        if a >= p.len() || p[a] != q[b] {
            break;
        }
        a += 1;
        b += 1;
    }
    if a < p.len() || b < q.len() {
        return Err(MErr::Date(format!("Invalid date: {}", date_str)));
    }
    let traits = traits_of(fmt);
    let mut when = when;
    if !traits.0 {
        let (_, m, d) = when.ymd();
        if let Some(yy) = YEAR_DIRECTIVE.with(|y| *y.borrow()) {
            when = Date::checked(yy, m, d).map_err(MErr::Other)?;
        } else {
            let reference = current_date();
            when = Date::checked(reference.year(), m, d).map_err(MErr::Other)?;
            if when.month() > reference.month() {
                when = when.add_years(-1);
            }
        }
    }
    Ok(Some((when, traits)))
}

fn parse_mask(date_str: &str) -> Result<(Date, (bool, bool, bool)), MErr> {
    for fmt in readers() {
        if let Some(r) = parse_mask_routine(date_str, &fmt)? {
            return Ok(r);
        }
    }
    Err(MErr::Date(format!("Invalid date: {}", date_str)))
}

/// Parse a date; also returns the traits (has_year, has_month, has_day) of the matching format.
pub fn parse_date_traits(date_str: &str) -> Res<(Date, (bool, bool, bool))> {
    parse_mask(date_str).map_err(|e| e.msg())
}

pub fn parse_date(s: &str) -> Res<Date> {
    parse_date_traits(s).map(|x| x.0)
}

fn datetime_from_ptm(tm: &PTm) -> Res<DateTime> {
    let d = date_from_tm(tm)?;
    let total = d.0 as i64 * 86400 + tm.hour as i64 * 3600 + tm.min as i64 * 60 + tm.sec as i64;
    Ok(DateTime { date: Date(total.div_euclid(86400) as i32), secs: total.rem_euclid(86400) as i32 })
}

pub fn parse_datetime(s: &str) -> Res<DateTime> {
    if s.len() > 127 {
        return Err(format!("Invalid date: {}", s));
    }
    let buf: String = s.chars().map(|c| if c == '.' || c == '-' { '/' } else { c }).collect();
    for fmt in ["%Y/%m/%d %H:%M:%S", "%m/%d/%Y %H:%M:%S"] {
        let mut tm = PTm::zero();
        if strptime_c(&buf, fmt, &mut tm) {
            return datetime_from_ptm(&tm);
        }
    }
    Err(format!("Invalid date/time: {}", s))
}

/// boost::posix_time::duration_from_string (separators "-:,."), seconds; None when it throws.
fn duration_from_string(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.is_empty() {
        return None;
    }
    let neg = b[0] == b'-';
    let mut vals: Vec<i64> = Vec::new();
    for tok in s.split(|c| matches!(c, '-' | ':' | ',' | '.')).filter(|t| !t.is_empty()) {
        let t = tok.strip_prefix('+').unwrap_or(tok);
        if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if vals.len() < 3 {
            let v: i64 = t.parse().ok()?;
            if v > i32::MAX as i64 {
                return None;
            }
            vals.push(v);
        } else if vals.len() == 3 {
            vals.push(0);
        }
    }
    let h = *vals.first().unwrap_or(&0);
    let m = *vals.get(1).unwrap_or(&0) as u16 as i64;
    let sec = *vals.get(2).unwrap_or(&0) as u16 as i64;
    let total = h * 3600 + m * 60 + sec;
    Some(if neg { -total } else { total })
}

/// A datetime written as `<date> <time>` or `<date>@<time>`.
pub fn try_parse_datetime(s: &str) -> Option<DateTime> {
    if s.len() > 127 {
        return None;
    }
    let sep = s.find(|c| c == ' ' || c == '@')?;
    let day = parse_date(&s[..sep]).ok()?;
    let tod = duration_from_string(&s[sep + 1..])?;
    let total = day.0 as i64 * 86400 + tod;
    Some(DateTime { date: Date(total.div_euclid(86400) as i32), secs: total.rem_euclid(86400) as i32 })
}

/// parse_date_expr: a date, or the beginning of a period expression.
pub fn parse_date_expr(s: &str) -> Res<Date> {
    if let Ok(d) = parse_date(s) {
        return Ok(d);
    }
    let iv = parse_period(s)?;
    match iv.begin() {
        Some(d) => Ok(d),
        None => Err(format!("Invalid date: {}", s)),
    }
}

// ---------------------------------------------------------------------------------------------
// Durations, specifiers, ranges, intervals
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantum {
    Days,
    Weeks,
    Months,
    Quarters,
    Years,
}

#[derive(Clone, Copy, Debug)]
pub struct Duration {
    pub q: Quantum,
    pub len: i32,
}

impl Duration {
    pub fn add(&self, d: Date) -> Date {
        match self.q {
            Quantum::Days => d.add_days(self.len),
            Quantum::Weeks => d.add_days(7 * self.len),
            Quantum::Months => d.add_months(self.len),
            Quantum::Quarters => d.add_months(3 * self.len),
            Quantum::Years => d.add_years(self.len),
        }
    }
    pub fn subtract(&self, d: Date) -> Date {
        match self.q {
            Quantum::Days => d.add_days(-self.len),
            Quantum::Weeks => d.add_days(-7 * self.len),
            Quantum::Months => d.add_months(-self.len),
            Quantum::Quarters => d.add_months(-3 * self.len),
            Quantum::Years => d.add_years(-self.len),
        }
    }
    pub fn to_text(&self) -> String {
        let u = match self.q {
            Quantum::Days => "day",
            Quantum::Weeks => "week",
            Quantum::Months => "month",
            Quantum::Quarters => "quarter",
            Quantum::Years => "year",
        };
        format!("{} {}{}", self.len, u, if self.len > 1 { "s" } else { "" })
    }
    pub fn find_nearest(date: Date, q: Quantum) -> Date {
        let (y, m, _) = date.ymd();
        let mut result = match q {
            Quantum::Years => Date::new(y, 1, 1),
            Quantum::Quarters => {
                let qm = ((m - 1) / 3) * 3 + 1;
                Date::new(y, qm, 1)
            }
            Quantum::Months => Date::new(y, m, 1),
            Quantum::Weeks => {
                let sow = START_OF_WEEK.with(|s| *s.borrow());
                let mut r = date;
                while r.dow() != sow {
                    r = r.add_days(-1);
                }
                r
            }
            Quantum::Days => date,
        };
        let shift = DAY_OF_PERIOD.with(|d| *d.borrow());
        if shift != 0 && q != Quantum::Weeks && q != Quantum::Days {
            result = result.add_days(shift);
            if result > date {
                result = match q {
                    Quantum::Years => result.add_years(-1),
                    Quantum::Quarters => result.add_months(-3),
                    _ => result.add_months(-1),
                };
            }
        }
        result
    }
}

/// The original divides by zero for `every 0 weeks`; the process dies of SIGFPE (status 136).
fn crash_with_sigfpe() -> Res<()> {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!("xor edx, edx", "div {z}", z = in(reg) 0u64, inout("rax") 1u64 => _, out("rdx") _, options(nostack));
    }
    Err("integer divide by zero".into())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DateSpec {
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub day: Option<u32>,
    pub wday: Option<u32>,
}

impl DateSpec {
    pub fn from_date(d: Date) -> DateSpec {
        let (y, m, dd) = d.ymd();
        DateSpec { year: Some(y), month: Some(m), day: Some(dd), wday: None }
    }
    fn from_date_traits(d: Date, t: (bool, bool, bool)) -> DateSpec {
        let (y, m, dd) = d.ymd();
        DateSpec { year: if t.0 { Some(y) } else { None }, month: if t.1 { Some(m) } else { None }, day: if t.2 { Some(dd) } else { None }, wday: None }
    }
    pub fn try_begin(&self) -> Res<Date> {
        if self.day.is_some() && self.wday.is_some() {
            return Err("Assertion failed in \"/work/src/times.cc\", line 489:abacus::date_t abacus::date_specifier_t::begin() const: !wday".into());
        }
        let y = self.year.unwrap_or_else(|| current_date().year());
        Date::checked(y, self.month.unwrap_or(1), self.day.unwrap_or(1))
    }
    pub fn try_end(&self) -> Res<Date> {
        let b = self.try_begin()?;
        if self.day.is_some() || self.wday.is_some() {
            Ok(b.add_days(1))
        } else if self.month.is_some() {
            Ok(b.add_months(1))
        } else if self.year.is_some() {
            Ok(b.add_years(1))
        } else {
            Err("Assertion failed in \"/work/src/times.cc\", line 517:abacus::date_t abacus::date_specifier_t::end() const: false".into())
        }
    }
    pub fn begin(&self) -> Date {
        self.try_begin().unwrap_or(Date(0))
    }
    pub fn end(&self) -> Date {
        self.try_end().unwrap_or(Date(0))
    }
    fn to_text(&self) -> String {
        let mut s = String::new();
        if let Some(y) = self.year {
            s.push_str(&format!(" year {}", y));
        }
        if let Some(m) = self.month {
            s.push_str(&format!(" month {}", MONTHS[(m.clamp(1, 12) - 1) as usize]));
        }
        if let Some(d) = self.day {
            s.push_str(&format!(" day {}", d));
        }
        if let Some(w) = self.wday {
            s.push_str(&format!(" wday {}", DAYS[(w % 7) as usize]));
        }
        s
    }
}

#[derive(Clone, Debug)]
pub enum Range {
    Spec(DateSpec),
    Range { begin: Option<DateSpec>, end: Option<DateSpec>, end_inclusive: bool },
}

impl Range {
    fn try_begin(&self) -> Res<Option<Date>> {
        match self {
            Range::Spec(s) => s.try_begin().map(Some),
            Range::Range { begin, .. } => match begin {
                Some(b) => b.try_begin().map(Some),
                None => Ok(None),
            },
        }
    }
    fn try_end(&self) -> Res<Option<Date>> {
        match self {
            Range::Spec(s) => s.try_end().map(Some),
            Range::Range { end, end_inclusive, .. } => match end {
                Some(e) => (if *end_inclusive { e.try_end() } else { e.try_begin() }).map(Some),
                None => Ok(None),
            },
        }
    }
    fn to_text(&self) -> String {
        match self {
            Range::Spec(s) => format!("in{}", s.to_text()),
            Range::Range { begin, end, .. } => {
                let mut s = String::new();
                if let Some(b) = begin {
                    s.push_str(&format!("from{}", b.to_text()));
                }
                if let Some(e) = end {
                    s.push_str(&format!(" to{}", e.to_text()));
                }
                s
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Interval {
    pub range: Option<Range>,
    pub start: Option<Date>,
    pub finish: Option<Date>,
    pub aligned: bool,
    pub next: Option<Date>,
    pub duration: Option<Duration>,
    pub end_of_duration: Option<Date>,
    pub since_specified: bool,
}

impl Interval {
    pub fn range_begin(&self) -> Option<Date> {
        self.range.as_ref().and_then(|r| r.try_begin().ok().flatten())
    }
    pub fn range_end(&self) -> Option<Date> {
        self.range.as_ref().and_then(|r| r.try_end().ok().flatten())
    }
    fn range_begin_checked(&self) -> Res<Option<Date>> {
        match &self.range {
            Some(r) => r.try_begin(),
            None => Ok(None),
        }
    }
    fn range_end_checked(&self) -> Res<Option<Date>> {
        match &self.range {
            Some(r) => r.try_end(),
            None => Ok(None),
        }
    }
    pub fn begin(&self) -> Option<Date> {
        self.start.or_else(|| self.range_begin())
    }
    pub fn end(&self) -> Option<Date> {
        self.finish.or_else(|| self.range_end())
    }
    pub fn begin_has_year(&self) -> bool {
        match &self.range {
            Some(Range::Spec(s)) => s.year.is_some(),
            Some(Range::Range { begin, .. }) => begin.map(|b| b.year.is_some()).unwrap_or(false),
            None => false,
        }
    }
    pub fn is_valid(&self) -> bool {
        self.start.is_some()
    }
    pub fn resolve_end(&mut self) {
        if let (Some(s), None, Some(d)) = (self.start, self.end_of_duration, self.duration) {
            self.end_of_duration = Some(d.add(s));
        }
        if let (Some(f), Some(e)) = (self.finish, self.end_of_duration) {
            if e > f {
                self.end_of_duration = Some(f);
            }
        }
        if self.start.is_some() && self.next.is_none() {
            self.next = self.end_of_duration;
        }
    }
    pub fn stabilize(&mut self, date: Option<Date>, align_intervals: bool) -> Res<()> {
        if let (Some(date), false) = (date, self.aligned) {
            if let Some(dur) = self.duration {
                let initial_start = match self.start {
                    Some(s) => Some(s),
                    None => self.range_begin_checked()?,
                };
                let initial_finish = match self.finish {
                    Some(f) => Some(f),
                    None => self.range_end_checked()?,
                };
                let when = self.start.unwrap_or(date);
                match dur.q {
                    Quantum::Months | Quantum::Quarters | Quantum::Years => {
                        if align_intervals && self.since_specified {
                            self.start = Some(when);
                        } else if let (true, Some(is)) = (self.since_specified, initial_start) {
                            let mut st = is;
                            let mut nx = dur.add(st);
                            while nx <= when {
                                st = nx;
                                nx = dur.add(st);
                            }
                            self.start = Some(st);
                        } else {
                            self.start = Some(Duration::find_nearest(when, dur.q));
                        }
                    }
                    Quantum::Weeks => {
                        if align_intervals && self.since_specified {
                            self.start = Some(when);
                        } else if let (true, Some(is)) = (self.since_specified, initial_start) {
                            let mut st = is;
                            let mut nx = dur.add(st);
                            while nx <= when {
                                st = nx;
                                nx = dur.add(st);
                            }
                            self.start = Some(st);
                        } else {
                            let period = dur.len * 7;
                            if period == 0 {
                                return crash_with_sigfpe();
                            }
                            self.start = Some(Duration::find_nearest(when.add_days(-(period + 400 % period)), dur.q));
                        }
                    }
                    Quantum::Days => self.start = Some(when),
                }
                while let Some(st) = self.start {
                    if st >= date {
                        break;
                    }
                    let mut ni = self.clone();
                    ni.inc()?;
                    match ni.start {
                        Some(ns) if ns <= date => *self = ni,
                        _ => {
                            self.end_of_duration = None;
                            self.next = None;
                            break;
                        }
                    }
                }
                if let Some(is) = initial_start {
                    if self.start.map(|s| s < is).unwrap_or(true) {
                        self.resolve_end();
                        self.start = Some(is);
                        if let Some(e) = self.end_of_duration {
                            if e <= is {
                                self.end_of_duration = None;
                                self.next = None;
                                self.resolve_end();
                            }
                        }
                    }
                }
                if let Some(ifin) = initial_finish {
                    if self.finish.map(|f| f > ifin).unwrap_or(true) {
                        self.finish = Some(ifin);
                    }
                }
            } else if self.range.is_some() {
                self.start = self.range_begin_checked()?;
                self.finish = self.range_end_checked()?;
            }
            self.aligned = true;
        }
        if self.duration.is_none() {
            if self.start.is_none() && self.finish.is_none() {
                return Err("Invalid date interval: neither start, nor finish, nor duration".into());
            }
        } else {
            self.resolve_end();
        }
        Ok(())
    }
    pub fn find_period(&mut self, date: Date, align_intervals: bool, allow_shift: bool) -> Res<bool> {
        self.stabilize(Some(date), align_intervals)?;
        if let Some(f) = self.finish {
            if date > f {
                return Ok(false);
            }
        }
        let start = match self.start {
            None => return Err("Date interval is improperly initialized".into()),
            Some(s) => s,
        };
        if date < start {
            return Ok(false);
        }
        let eod = match self.end_of_duration {
            Some(e) => {
                if date < e {
                    return Ok(true);
                }
                e
            }
            None => return Ok(false),
        };
        let dur = match self.duration {
            Some(d) => d,
            None => return Ok(false),
        };
        let mut scan = start;
        let mut end_of_scan = eod;
        while date >= scan && self.finish.map(|f| scan < f).unwrap_or(true) {
            if date < end_of_scan {
                self.start = Some(scan);
                self.end_of_duration = Some(end_of_scan);
                self.next = None;
                self.resolve_end();
                return Ok(true);
            } else if !allow_shift {
                break;
            }
            scan = dur.add(scan);
            end_of_scan = dur.add(scan);
        }
        Ok(false)
    }
    pub fn within_period(&mut self, date: Date) -> Res<bool> {
        self.find_period(date, false, false)
    }
    pub fn inc(&mut self) -> Res<()> {
        if self.start.is_none() {
            return Err("Cannot increment an unstarted date interval".into());
        }
        self.stabilize(None, false)?;
        let dur = match self.duration {
            Some(d) => d,
            None => return Err("Cannot increment a date interval without a duration".into()),
        };
        let nx = match self.next {
            Some(n) => n,
            None => return Err("Assertion failed: next".into()),
        };
        if self.finish.map(|f| nx >= f).unwrap_or(false) {
            self.start = None;
        } else {
            self.start = Some(nx);
            self.end_of_duration = Some(dur.add(nx));
        }
        self.next = None;
        self.resolve_end();
        Ok(())
    }
    pub fn inclusive_end(&self) -> Option<Date> {
        self.end_of_duration.map(|d| d.add_days(-1))
    }

    /// date_interval_t::dump (used by the `period` command).
    pub fn dump(&mut self, out: &mut String) -> Res<()> {
        out.push_str("--- Before stabilization ---\n");
        self.dump_state(out);
        let when = match self.start {
            Some(s) => s,
            None => match &self.range {
                Some(r) => match r.try_begin()? {
                    Some(d) => d,
                    None => current_date(),
                },
                None => current_date(),
            },
        };
        self.stabilize(Some(when), false)?;
        out.push_str("\n--- After stabilization ---\n");
        self.dump_state(out);
        out.push_str("\n--- Sample dates in range (max. 20) ---\n");
        let mut last: Option<Date> = None;
        let mut i = 0;
        while i < 20 {
            let start = match self.start {
                Some(s) => s,
                None => break,
            };
            if last == Some(start) {
                break;
            }
            out.push_str(&format!("{:>2}: {}", i + 1, format_date_printed(start)));
            if self.duration.is_some() {
                if let Some(e) = self.inclusive_end() {
                    out.push_str(&format!(" -- {}", format_date_printed(e)));
                }
            }
            out.push('\n');
            if self.duration.is_none() {
                break;
            }
            last = Some(start);
            i += 1;
            self.inc()?;
        }
        Ok(())
    }
    fn dump_state(&self, out: &mut String) {
        if let Some(r) = &self.range {
            out.push_str(&format!("   range: {}\n", r.to_text()));
        }
        if let Some(s) = self.start {
            out.push_str(&format!("   start: {}\n", format_date_printed(s)));
        }
        if let Some(f) = self.finish {
            out.push_str(&format!("  finish: {}\n", format_date_printed(f)));
        }
        if let Some(d) = self.duration {
            out.push_str(&format!("duration: {}\n", d.to_text()));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Period expression lexer and parser
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum K {
    Unknown,
    Date,
    Int,
    Slash,
    Dash,
    Dot,
    AMonth,
    AWday,
    Ago,
    Hence,
    Since,
    Until,
    In,
    This,
    Next,
    Last,
    Every,
    Today,
    Tomorrow,
    Yesterday,
    Year,
    Quarter,
    Month,
    Week,
    Day,
    Yearly,
    Quarterly,
    Bimonthly,
    Monthly,
    Biweekly,
    Weekly,
    Daily,
    Years,
    Quarters,
    Months,
    Weeks,
    Days,
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: K,
    int: u16,
    text: String,
    num: u32, // month (1..12) or weekday (0..6)
    spec: DateSpec,
}

impl Token {
    fn new(kind: K) -> Token {
        Token { kind, int: 0, text: String::new(), num: 0, spec: DateSpec::default() }
    }
    fn to_text(&self) -> String {
        match self.kind {
            K::Unknown => self.text.clone(),
            K::Date => self.spec.to_text(),
            K::Int => format!("{}", self.int),
            K::Slash => "/".into(),
            K::Dash => "-".into(),
            K::Dot => ".".into(),
            K::AMonth => MONTHS[(self.num - 1) as usize].into(),
            K::AWday => DAYS[self.num as usize].into(),
            K::Ago => "ago".into(),
            K::Hence => "hence".into(),
            K::Since => "since".into(),
            K::Until => "until".into(),
            K::In => "in".into(),
            K::This => "this".into(),
            K::Next => "next".into(),
            K::Last => "last".into(),
            K::Every => "every".into(),
            K::Today => "today".into(),
            K::Tomorrow => "tomorrow".into(),
            K::Yesterday => "yesterday".into(),
            K::Year => "year".into(),
            K::Quarter => "quarter".into(),
            K::Month => "month".into(),
            K::Week => "week".into(),
            K::Day => "day".into(),
            K::Yearly => "yearly".into(),
            K::Quarterly => "quarterly".into(),
            K::Bimonthly => "bimonthly".into(),
            K::Monthly => "monthly".into(),
            K::Biweekly => "biweekly".into(),
            K::Weekly => "weekly".into(),
            K::Daily => "daily".into(),
            K::Years => "years".into(),
            K::Quarters => "quarters".into(),
            K::Months => "months".into(),
            K::Weeks => "weeks".into(),
            K::Days => "days".into(),
            K::End => "<EOF>".into(),
        }
    }
    fn kind_name(&self) -> &'static str {
        match self.kind {
            K::Unknown => "UNKNOWN",
            K::Date => "TOK_DATE",
            K::Int => "TOK_INT",
            K::Slash => "TOK_SLASH",
            K::Dash => "TOK_DASH",
            K::Dot => "TOK_DOT",
            K::AMonth => "TOK_A_MONTH",
            K::AWday => "TOK_A_WDAY",
            K::Ago => "TOK_AGO",
            K::Hence => "TOK_HENCE",
            K::Since => "TOK_SINCE",
            K::Until => "TOK_UNTIL",
            K::In => "TOK_IN",
            K::This => "TOK_THIS",
            K::Next => "TOK_NEXT",
            K::Last => "TOK_LAST",
            K::Every => "TOK_EVERY",
            K::Today => "TOK_TODAY",
            K::Tomorrow => "TOK_TOMORROW",
            K::Yesterday => "TOK_YESTERDAY",
            K::Year => "TOK_YEAR",
            K::Quarter => "TOK_QUARTER",
            K::Month => "TOK_MONTH",
            K::Week => "TOK_WEEK",
            K::Day => "TOK_DAY",
            K::Yearly => "TOK_YEARLY",
            K::Quarterly => "TOK_QUARTERLY",
            K::Bimonthly => "TOK_BIMONTHLY",
            K::Monthly => "TOK_MONTHLY",
            K::Biweekly => "TOK_BIWEEKLY",
            K::Weekly => "TOK_WEEKLY",
            K::Daily => "TOK_DAILY",
            K::Years => "TOK_YEARS",
            K::Quarters => "TOK_QUARTERS",
            K::Months => "TOK_MONTHS",
            K::Weeks => "TOK_WEEKS",
            K::Days => "TOK_DAYS",
            K::End => "END_REACHED",
        }
    }
    /// token_t::unexpected()
    fn unexpected(&self) -> String {
        if self.kind == K::End {
            "Unexpected end of expression".to_string()
        } else {
            format!("Unexpected date period token '{}'", self.to_text())
        }
    }
}

struct Lexer {
    s: Vec<u8>,
    pos: usize,
    cache: Token,
}

fn lex_keyword(t: &str) -> Option<K> {
    Some(match t {
        "ago" => K::Ago,
        "hence" => K::Hence,
        "from" | "since" => K::Since,
        "to" | "until" => K::Until,
        "in" => K::In,
        "this" => K::This,
        "next" => K::Next,
        "last" => K::Last,
        "every" => K::Every,
        "today" => K::Today,
        "tomorrow" => K::Tomorrow,
        "yesterday" | "yday" => K::Yesterday,
        "year" => K::Year,
        "quarter" => K::Quarter,
        "month" => K::Month,
        "week" => K::Week,
        "day" => K::Day,
        "yearly" => K::Yearly,
        "quarterly" => K::Quarterly,
        "bimonthly" => K::Bimonthly,
        "monthly" => K::Monthly,
        "biweekly" => K::Biweekly,
        "weekly" => K::Weekly,
        "daily" => K::Daily,
        "years" => K::Years,
        "quarters" => K::Quarters,
        "months" => K::Months,
        "weeks" => K::Weeks,
        "days" => K::Days,
        _ => return None,
    })
}

const BAD_CAST: &str = "bad lexical cast: source type value could not be interpreted as target";

impl Lexer {
    fn new(s: &str) -> Lexer {
        Lexer { s: s.as_bytes().to_vec(), pos: 0, cache: Token::new(K::Unknown) }
    }
    fn next_token(&mut self) -> Res<Token> {
        if self.cache.kind != K::Unknown {
            let t = self.cache.clone();
            self.cache = Token::new(K::Unknown);
            return Ok(t);
        }
        while self.pos < self.s.len() && is_space(self.s[self.pos]) {
            self.pos += 1;
        }
        if self.pos >= self.s.len() {
            return Ok(Token::new(K::End));
        }
        match self.s[self.pos] {
            b'/' => {
                self.pos += 1;
                return Ok(Token::new(K::Slash));
            }
            b'-' => {
                self.pos += 1;
                return Ok(Token::new(K::Dash));
            }
            b'.' => {
                self.pos += 1;
                return Ok(Token::new(K::Dot));
            }
            _ => {}
        }
        let c0 = self.s[self.pos];
        if c0.is_ascii_digit() {
            let mut i = self.pos;
            while i < self.s.len() && !is_space(self.s[i]) {
                i += 1;
            }
            let possible: String = String::from_utf8_lossy(&self.s[self.pos..i]).into_owned();
            match parse_mask(&possible) {
                Ok((d, tr)) => {
                    self.pos = i;
                    let mut t = Token::new(K::Date);
                    t.spec = DateSpec::from_date_traits(d, tr);
                    return Ok(t);
                }
                Err(MErr::Date(m)) => {
                    if possible.contains('/') || possible.contains('-') || possible.contains('.') {
                        return Err(m);
                    }
                }
                Err(MErr::Other(m)) => return Err(m),
            }
        }
        let alnum = self.s[self.pos].is_ascii_alphanumeric();
        let mut term: Vec<u8> = Vec::new();
        while self.pos < self.s.len() && !is_space(self.s[self.pos]) && self.s[self.pos].is_ascii_alphanumeric() == alnum {
            term.push(self.s[self.pos]);
            self.pos += 1;
        }
        if term.is_empty() {
            return Err(format!("Invalid char '{}'", self.s[self.pos] as char));
        }
        if term[0].is_ascii_digit() {
            let txt = String::from_utf8_lossy(&term).into_owned();
            if txt.bytes().all(|c| c.is_ascii_digit()) {
                if let Ok(v) = txt.parse::<u16>() {
                    let mut t = Token::new(K::Int);
                    t.int = v;
                    return Ok(t);
                }
            }
            return Err(BAD_CAST.to_string());
        } else if term[0].is_ascii_alphabetic() {
            let t = String::from_utf8_lossy(&term).to_lowercase();
            if let Some(m) = string_to_month_of_year(&t) {
                let mut k = Token::new(K::AMonth);
                k.num = m;
                return Ok(k);
            } else if let Some(w) = string_to_day_of_week(&t) {
                let mut k = Token::new(K::AWday);
                k.num = w;
                return Ok(k);
            } else if let Some(k) = lex_keyword(&t) {
                return Ok(Token::new(k));
            }
            let mut k = Token::new(K::Unknown);
            k.text = t;
            return Ok(k);
        }
        Err(format!("Invalid char '{}'", term[0] as char))
    }
    fn peek_token(&mut self) -> Res<Token> {
        if self.cache.kind == K::Unknown {
            self.cache = self.next_token()?;
        }
        Ok(self.cache.clone())
    }
}

/// boost date arithmetic leaving 1400..9999 throws.
fn check_year_range(d: Date) -> Res<()> {
    let y = d.year();
    if (1400..=9999).contains(&y) {
        Ok(())
    } else {
        Err("Year is out of valid range: 1400..9999".into())
    }
}

fn wday_bad_variant() -> String {
    "std::get: wrong index for variant".to_string()
}

fn determine_when(lex: &mut Lexer, tok: &mut Token, spec: &mut DateSpec) -> Res<()> {
    let today = current_date();
    match tok.kind {
        K::Date => *spec = tok.spec,
        K::Int => {
            let amount = tok.int as i32;
            let mut adjust = 0i32;
            *tok = lex.peek_token()?;
            let kind = tok.kind;
            let is_unit = matches!(kind, K::Year | K::Years | K::Quarter | K::Quarters | K::Month | K::Months | K::Week | K::Weeks | K::Day | K::Days);
            if is_unit {
                lex.next_token()?;
                *tok = lex.next_token()?;
                match tok.kind {
                    K::Ago => adjust = -1,
                    K::Hence => adjust = 1,
                    _ => return Err(tok.unexpected()),
                }
            }
            let mut when = today;
            match kind {
                K::Year | K::Years => when = when.add_years(amount * adjust),
                K::Quarter | K::Quarters => when = when.add_months(amount * 3 * adjust),
                K::Month | K::Months => when = when.add_months(amount * adjust),
                K::Week | K::Weeks => when = when.add_days(7 * amount * adjust),
                K::Day | K::Days => when = when.add_days(amount * adjust),
                _ => {
                    if amount > 31 {
                        spec.year = Some(amount);
                    } else if amount == 0 {
                        return Err("Day of month value is out of range 1..31".into());
                    } else {
                        spec.day = Some(amount as u32);
                    }
                }
            }
            if adjust != 0 {
                check_year_range(when)?;
                *spec = DateSpec::from_date(when);
            }
        }
        K::This | K::Next | K::Last => {
            let adjust: i32 = match tok.kind {
                K::Next => 1,
                K::Last => -1,
                _ => 0,
            };
            *tok = lex.next_token()?;
            match tok.kind {
                K::AMonth => {
                    let temp = Date::checked(today.year(), tok.num, 1)?.add_years(adjust);
                    *spec = DateSpec { year: Some(temp.year()), month: Some(temp.month()), day: None, wday: None };
                }
                K::AWday => return Err(wday_bad_variant()),
                K::Year => {
                    let t = today.add_years(adjust);
                    *spec = DateSpec { year: Some(t.year()), ..Default::default() };
                }
                K::Quarter => {
                    let mut base = Duration::find_nearest(today, Quantum::Quarters);
                    let temp;
                    if adjust < 0 {
                        temp = base.add_months(3 * adjust);
                    } else if adjust == 0 {
                        temp = base.add_months(3);
                    } else {
                        base = base.add_months(3 * adjust);
                        temp = base.add_months(3 * adjust);
                    }
                    *spec = DateSpec::from_date(if adjust < 0 { temp } else { base });
                }
                K::Week => {
                    let mut base = Duration::find_nearest(today, Quantum::Weeks);
                    let temp;
                    if adjust < 0 {
                        temp = base.add_days(7 * adjust);
                    } else if adjust == 0 {
                        temp = base.add_days(7);
                    } else {
                        base = base.add_days(7 * adjust);
                        temp = base.add_days(7 * adjust);
                    }
                    *spec = DateSpec::from_date(if adjust < 0 { temp } else { base });
                }
                K::Day => *spec = DateSpec::from_date(today.add_days(adjust)),
                _ => {
                    let t = today.add_months(adjust);
                    *spec = DateSpec { year: Some(t.year()), month: Some(t.month()), day: None, wday: None };
                }
            }
        }
        K::AMonth => {
            spec.month = Some(tok.num);
            *tok = lex.peek_token()?;
            if tok.kind == K::Int {
                spec.year = Some(tok.int as i32);
            }
        }
        K::AWday => spec.wday = Some(tok.num),
        K::Today => *spec = DateSpec::from_date(today),
        K::Tomorrow => *spec = DateSpec::from_date(today.add_days(1)),
        K::Yesterday => *spec = DateSpec::from_date(today.add_days(-1)),
        _ => return Err(tok.unexpected()),
    }
    Ok(())
}

fn quantum_of_plural(k: K) -> Option<Quantum> {
    match k {
        K::Years => Some(Quantum::Years),
        K::Quarters => Some(Quantum::Quarters),
        K::Months => Some(Quantum::Months),
        K::Weeks => Some(Quantum::Weeks),
        K::Days => Some(Quantum::Days),
        _ => None,
    }
}
fn quantum_of_singular(k: K) -> Option<Quantum> {
    match k {
        K::Year => Some(Quantum::Years),
        K::Quarter => Some(Quantum::Quarters),
        K::Month => Some(Quantum::Months),
        K::Week => Some(Quantum::Weeks),
        K::Day => Some(Quantum::Days),
        _ => None,
    }
}

fn parse_period_text(s: &str) -> Res<Interval> {
    let mut lex = Lexer::new(s);
    let mut since: Option<DateSpec> = None;
    let mut until: Option<DateSpec> = None;
    let mut incl: Option<DateSpec> = None;
    let mut period = Interval::default();
    let today = current_date();
    let mut end_inclusive = false;
    loop {
        let mut tok = lex.next_token()?;
        if tok.kind == K::End {
            break;
        }
        match tok.kind {
            K::Date | K::Int | K::AMonth | K::AWday => {
                let mut sp = incl.unwrap_or_default();
                determine_when(&mut lex, &mut tok, &mut sp)?;
                incl = Some(sp);
            }
            K::Dash => {
                if let Some(inc) = incl {
                    since = Some(inc);
                    let mut u = DateSpec::default();
                    incl = None;
                    tok = lex.next_token()?;
                    determine_when(&mut lex, &mut tok, &mut u)?;
                    until = Some(u);
                    end_inclusive = true;
                } else {
                    return Err(tok.unexpected());
                }
            }
            K::Since => {
                if since.is_some() {
                    return Err(tok.unexpected());
                }
                let mut sp = DateSpec::default();
                tok = lex.next_token()?;
                determine_when(&mut lex, &mut tok, &mut sp)?;
                since = Some(sp);
            }
            K::Until => {
                if until.is_some() {
                    return Err(tok.unexpected());
                }
                let mut sp = DateSpec::default();
                tok = lex.next_token()?;
                determine_when(&mut lex, &mut tok, &mut sp)?;
                until = Some(sp);
            }
            K::In => {
                if incl.is_some() {
                    return Err(tok.unexpected());
                }
                let mut sp = DateSpec::default();
                tok = lex.next_token()?;
                determine_when(&mut lex, &mut tok, &mut sp)?;
                incl = Some(sp);
            }
            K::This | K::Next | K::Last => {
                let mut adjust: i32 = match tok.kind {
                    K::Next => 1,
                    K::Last => -1,
                    _ => 0,
                };
                tok = lex.next_token()?;
                match tok.kind {
                    K::Int => {
                        let amount = tok.int as i32;
                        let mut base = today;
                        let mut end = today;
                        if adjust == 0 {
                            adjust = 1;
                        }
                        tok = lex.next_token()?;
                        match tok.kind {
                            K::Years => base = base.add_years(amount * adjust),
                            K::Quarters => base = base.add_months(amount * adjust * 3),
                            K::Months => base = base.add_months(amount * adjust),
                            K::Weeks => base = base.add_days(7 * amount * adjust),
                            K::Days => base = base.add_days(amount * adjust),
                            _ => return Err(tok.unexpected()),
                        }
                        check_year_range(base)?;
                        if adjust >= 0 {
                            std::mem::swap(&mut base, &mut end);
                        }
                        since = Some(DateSpec::from_date(base));
                        until = Some(DateSpec::from_date(end));
                    }
                    K::AMonth => {
                        let mut sp = DateSpec::default();
                        determine_when(&mut lex, &mut tok, &mut sp)?;
                        let m = sp.month.unwrap_or(1);
                        let temp = Date::checked(today.year(), m, 1)?.add_years(adjust);
                        incl = Some(DateSpec { year: Some(temp.year()), month: Some(temp.month()), day: None, wday: None });
                    }
                    K::AWday => {
                        let mut sp = DateSpec::default();
                        determine_when(&mut lex, &mut tok, &mut sp)?;
                        let wd = sp.wday.unwrap_or(0);
                        let mut temp = Duration::find_nearest(today, Quantum::Weeks);
                        while temp.dow() != wd {
                            temp = temp.add_days(1);
                        }
                        temp = temp.add_days(7 * adjust);
                        incl = Some(DateSpec::from_date(temp));
                    }
                    K::Year => {
                        let t = today.add_years(adjust);
                        incl = Some(DateSpec { year: Some(t.year()), ..Default::default() });
                    }
                    K::Quarter => {
                        let mut base = Duration::find_nearest(today, Quantum::Quarters);
                        let temp;
                        if adjust < 0 {
                            temp = base.add_months(3 * adjust);
                        } else if adjust == 0 {
                            temp = base.add_months(3);
                        } else {
                            base = base.add_months(3 * adjust);
                            temp = base.add_months(3 * adjust);
                        }
                        since = Some(DateSpec::from_date(if adjust < 0 { temp } else { base }));
                        until = Some(DateSpec::from_date(if adjust < 0 { base } else { temp }));
                    }
                    K::Week => {
                        let mut base = Duration::find_nearest(today, Quantum::Weeks);
                        let temp;
                        if adjust < 0 {
                            temp = base.add_days(7 * adjust);
                        } else if adjust == 0 {
                            temp = base.add_days(7);
                        } else {
                            base = base.add_days(7 * adjust);
                            temp = base.add_days(7 * adjust);
                        }
                        since = Some(DateSpec::from_date(if adjust < 0 { temp } else { base }));
                        until = Some(DateSpec::from_date(if adjust < 0 { base } else { temp }));
                    }
                    K::Day => incl = Some(DateSpec::from_date(today.add_days(adjust))),
                    _ => {
                        let t = today.add_months(adjust);
                        incl = Some(DateSpec { year: Some(t.year()), month: Some(t.month()), day: None, wday: None });
                    }
                }
            }
            K::Today => incl = Some(DateSpec::from_date(today)),
            K::Tomorrow => incl = Some(DateSpec::from_date(today.add_days(1))),
            K::Yesterday => incl = Some(DateSpec::from_date(today.add_days(-1))),
            K::Every => {
                tok = lex.next_token()?;
                if tok.kind == K::Int {
                    let q = tok.int as i32;
                    tok = lex.next_token()?;
                    match quantum_of_plural(tok.kind) {
                        Some(qu) => period.duration = Some(Duration { q: qu, len: q }),
                        None => return Err(tok.unexpected()),
                    }
                } else {
                    match quantum_of_singular(tok.kind) {
                        Some(qu) => period.duration = Some(Duration { q: qu, len: 1 }),
                        None => return Err(tok.unexpected()),
                    }
                }
            }
            K::Yearly => period.duration = Some(Duration { q: Quantum::Years, len: 1 }),
            K::Quarterly => period.duration = Some(Duration { q: Quantum::Quarters, len: 1 }),
            K::Bimonthly => period.duration = Some(Duration { q: Quantum::Months, len: 2 }),
            K::Monthly => period.duration = Some(Duration { q: Quantum::Months, len: 1 }),
            K::Biweekly => period.duration = Some(Duration { q: Quantum::Weeks, len: 2 }),
            K::Weekly => period.duration = Some(Duration { q: Quantum::Weeks, len: 1 }),
            K::Daily => period.duration = Some(Duration { q: Quantum::Days, len: 1 }),
            _ => return Err(tok.unexpected()),
        }
    }
    if since.is_some() || until.is_some() {
        period.range = Some(Range::Range { begin: since, end: until, end_inclusive });
        period.since_specified = since.is_some();
    } else if let Some(i) = incl {
        period.range = Some(Range::Spec(i));
    }
    Ok(period)
}

/// Parse a period expression. The range's dates are checked here (the original throws when the
/// interval first asks for begin()/end()).
pub fn parse_period(s: &str) -> Res<Interval> {
    let iv = parse_period_text(s)?;
    if let Some(r) = &iv.range {
        r.try_begin()?;
        if let Err(m) = r.try_end() {
            if !m.starts_with("Assertion failed") {
                return Err(m);
            }
        }
    }
    Ok(iv)
}

/// The `period` command: tokens, then the interval dump. Text produced before an error is kept in `out`.
pub fn period_command(arg: &str, out: &mut String) -> Res<()> {
    out.push_str("--- Period expression tokens ---\n");
    let mut lex = Lexer::new(arg);
    loop {
        let t = lex.next_token()?;
        out.push_str(&format!("{}: {}\n", t.kind_name(), t.to_text()));
        if t.kind == K::End {
            break;
        }
    }
    out.push('\n');
    let mut iv = parse_period_text(arg)?;
    iv.dump(out)
}
