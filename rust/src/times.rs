// Dates, date-times, period expressions.
use std::cell::RefCell;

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
}

pub fn real_now() -> DateTime {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    DateTime { date: Date((t.div_euclid(86400)) as i32), secs: t.rem_euclid(86400) as i32 }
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

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_FULL: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const DAYS_FULL: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

pub fn strftime(fmt: &str, d: Date, secs: i32) -> String {
    let (y, m, dd) = d.ymd();
    let mut out = String::new();
    let cs: Vec<char> = fmt.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c != '%' || i + 1 >= cs.len() {
            out.push(c);
            i += 1;
            continue;
        }
        i += 1;
        let f = cs[i];
        i += 1;
        match f {
            'Y' => out.push_str(&format!("{}", y)),
            'y' => out.push_str(&format!("{:02}", y.rem_euclid(100))),
            'm' => out.push_str(&format!("{:02}", m)),
            'd' => out.push_str(&format!("{:02}", dd)),
            'e' => out.push_str(&format!("{:2}", dd)),
            'b' | 'h' => out.push_str(MONTHS[(m - 1) as usize]),
            'B' => out.push_str(MONTHS_FULL[(m - 1) as usize]),
            'a' => out.push_str(DAYS[d.dow() as usize]),
            'A' => out.push_str(DAYS_FULL[d.dow() as usize]),
            'H' => out.push_str(&format!("{:02}", secs / 3600)),
            'M' => out.push_str(&format!("{:02}", (secs / 60) % 60)),
            'S' => out.push_str(&format!("{:02}", secs % 60)),
            'F' => out.push_str(&format!("{}-{:02}-{:02}", y, m, dd)),
            'T' => out.push_str(&format!("{:02}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60)),
            'j' => out.push_str(&format!("{:03}", d.0 - Date::new(y, 1, 1).0 + 1)),
            'u' => out.push_str(&format!("{}", if d.dow() == 0 { 7 } else { d.dow() })),
            'w' => out.push_str(&format!("{}", d.dow())),
            'D' => out.push_str(&format!("{:02}/{:02}/{:02}", m, dd, y.rem_euclid(100))),
            'n' => out.push('\n'),
            't' => out.push('\t'),
            '%' => out.push('%'),
            other => {
                out.push('%');
                out.push(other);
            }
        }
    }
    out
}

pub fn format_date_written(d: Date) -> String {
    strftime("%Y/%m/%d", d, 0)
}
pub fn format_datetime_written(t: DateTime) -> String {
    strftime("%Y/%m/%d %H:%M:%S", t.date, t.secs)
}

// ---- strptime-like parsing of the date formats ----

fn read_num(s: &[u8], i: &mut usize, maxd: usize) -> Option<i32> {
    let st = *i;
    while *i < s.len() && *i - st < maxd && s[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i == st {
        return None;
    }
    std::str::from_utf8(&s[st..*i]).ok()?.parse().ok()
}

fn try_format(buf: &str, fmt: &str) -> Option<(Option<i32>, u32, u32, bool)> {
    // returns (year, month, day, has_year)
    let s = buf.as_bytes();
    let f = fmt.as_bytes();
    let (mut i, mut j) = (0, 0);
    let mut year = None;
    let mut month = 1u32;
    let mut day = 1u32;
    let mut has_year = false;
    while j < f.len() {
        if f[j] == b'%' {
            j += 1;
            match f[j] {
                b'Y' => {
                    let v = read_num(s, &mut i, 4)?;
                    year = Some(v);
                    has_year = true;
                }
                b'y' => {
                    let v = read_num(s, &mut i, 2)?;
                    year = Some(if v < 69 { 2000 + v } else { 1900 + v });
                    has_year = true;
                }
                b'm' => {
                    let v = read_num(s, &mut i, 2)?;
                    if !(1..=12).contains(&v) {
                        return None;
                    }
                    month = v as u32;
                }
                b'd' => {
                    let v = read_num(s, &mut i, 2)?;
                    if !(1..=31).contains(&v) {
                        return None;
                    }
                    day = v as u32;
                }
                _ => return None,
            }
            j += 1;
        } else {
            if i >= s.len() || s[i] != f[j] {
                return None;
            }
            i += 1;
            j += 1;
        }
    }
    // strptime leaves trailing garbage unconsumed; the round-trip check handles it
    let _ = i;
    Some((year, month, day, has_year))
}

/// Parse a date; Err("Invalid date: ...") otherwise. Returns also the traits (has_year, has_month, has_day).
pub fn parse_date_traits(date_str: &str) -> Res<(Date, (bool, bool, bool))> {
    if date_str.len() >= 128 {
        return Err(format!("Invalid date: {}", date_str));
    }
    let buf: String = date_str.chars().map(|c| if c == '.' || c == '-' { '/' } else { c }).collect();
    let formats: [(&str, (bool, bool, bool)); 4] = [
        ("%m/%d", (false, true, true)),
        ("%Y/%m/%d", (true, true, true)),
        ("%Y/%m", (true, true, false)),
        ("%y/%m/%d", (true, true, true)),
    ];
    for (fmt, traits) in formats.iter() {
        // note: the original also has %Y-%m-%d and %m-%d variants, equivalent after normalization
        if let Some((year, month, day, has_year)) = try_format(&buf, fmt) {
            let default_year = YEAR_DIRECTIVE.with(|y| *y.borrow()).unwrap_or_else(|| current_date().year());
            let y = year.unwrap_or(default_year);
            if day > days_in_month(y, month) {
                if day <= 31 && (1..=12).contains(&month) && year.is_some() && *fmt == "%Y/%m/%d" {
                    return Err("Day of month is not valid for year".into());
                }
                continue;
            }
            let when = Date::new(y, month, day);
            // round-trip check
            let rt = match *fmt {
                "%m/%d" => format!("{:02}/{:02}", month, day),
                "%Y/%m/%d" => format!("{}/{:02}/{:02}", y, month, day),
                "%Y/%m" => format!("{}/{:02}", y, month),
                _ => format!("{:02}/{:02}/{:02}", y.rem_euclid(100), month, day),
            };
            let (p, q) = (rt.as_bytes(), buf.as_bytes());
            let (mut a, mut b) = (0, 0);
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
            if a != p.len() || b != q.len() {
                continue;
            }
            let mut when = when;
            if !has_year {
                if let Some(yy) = YEAR_DIRECTIVE.with(|y| *y.borrow()) {
                    when = Date::new(yy, month, day);
                } else {
                    let reference = EPOCH.with(|e| e.borrow().map(|x| x.date)).unwrap_or_else(current_date);
                    when = Date::new(reference.year(), month, day);
                    if month > reference.month() {
                        when = when.add_years(-1);
                    }
                }
            }
            return Ok((when, *traits));
        }
    }
    Err(format!("Invalid date: {}", date_str))
}

pub fn parse_date(s: &str) -> Res<Date> {
    parse_date_traits(s).map(|x| x.0)
}

pub fn parse_datetime(s: &str) -> Res<DateTime> {
    let buf: String = s.chars().map(|c| if c == '.' || c == '-' { '/' } else { c }).collect();
    let mut it = buf.splitn(2, ' ');
    let d = it.next().unwrap_or("");
    let t = it.next().unwrap_or("");
    if let Ok((dt, _)) = parse_date_traits(d) {
        let parts: Vec<&str> = t.split(':').collect();
        if parts.len() == 3 {
            if let (Ok(h), Ok(m), Ok(sec)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>(), parts[2].parse::<i32>()) {
                return Ok(DateTime { date: dt, secs: h * 3600 + m * 60 + sec });
            }
        }
    }
    Err(format!("Invalid date/time: {}", s))
}

// ---- period expressions ----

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
    pub fn find_nearest(date: Date, q: Quantum) -> Date {
        let (y, m, _) = date.ymd();
        match q {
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
        }
    }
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
    pub fn begin(&self) -> Date {
        let y = self.year.unwrap_or_else(|| current_date().year());
        Date::new(y, self.month.unwrap_or(1), self.day.unwrap_or(1))
    }
    pub fn end(&self) -> Date {
        if self.day.is_some() || self.wday.is_some() {
            self.begin().add_days(1)
        } else if self.month.is_some() {
            self.begin().add_months(1)
        } else {
            self.begin().add_years(1)
        }
    }
}

#[derive(Clone, Debug)]
pub enum Range {
    Spec(DateSpec),
    Range { begin: Option<DateSpec>, end: Option<DateSpec>, end_inclusive: bool },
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
        match &self.range {
            Some(Range::Spec(s)) => Some(s.begin()),
            Some(Range::Range { begin, .. }) => begin.map(|b| b.begin()),
            None => None,
        }
    }
    pub fn range_end(&self) -> Option<Date> {
        match &self.range {
            Some(Range::Spec(s)) => Some(s.end()),
            Some(Range::Range { end, end_inclusive, .. }) => end.map(|e| if *end_inclusive { e.end() } else { e.begin() }),
            None => None,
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
    pub fn resolve_end(&mut self) {
        if self.start.is_some() && self.end_of_duration.is_none() {
            self.end_of_duration = Some(self.duration.unwrap().add(self.start.unwrap()));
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
                let initial_start = self.start.or_else(|| self.begin());
                let initial_finish = self.finish.or_else(|| self.end());
                let when = self.start.unwrap_or(date);
                match dur.q {
                    Quantum::Months | Quantum::Quarters | Quantum::Years => {
                        if align_intervals && self.since_specified {
                            self.start = Some(when);
                        } else if self.since_specified && initial_start.is_some() {
                            let mut st = initial_start.unwrap();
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
                        } else if self.since_specified && initial_start.is_some() {
                            let mut st = initial_start.unwrap();
                            let mut nx = dur.add(st);
                            while nx <= when {
                                st = nx;
                                nx = dur.add(st);
                            }
                            self.start = Some(st);
                        } else {
                            let period = dur.len * 7;
                            self.start = Some(Duration::find_nearest(when.add_days(-(period + 400 % period)), dur.q));
                        }
                    }
                    Quantum::Days => self.start = Some(when),
                }
                while self.start.unwrap() < date {
                    let mut ni = self.clone();
                    ni.inc()?;
                    if ni.start.is_some() && ni.start.unwrap() <= date {
                        *self = ni;
                    } else {
                        self.end_of_duration = None;
                        self.next = None;
                        break;
                    }
                }
                if let Some(is) = initial_start {
                    if self.start.is_none() || self.start.unwrap() < is {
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
                    if self.finish.is_none() || self.finish.unwrap() > ifin {
                        self.finish = Some(ifin);
                    }
                }
            } else if self.range.is_some() {
                self.start = self.range_begin();
                self.finish = self.range_end();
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
        match self.end_of_duration {
            Some(e) => {
                if date < e {
                    return Ok(true);
                }
            }
            None => return Ok(false),
        }
        let dur = self.duration.unwrap();
        let mut scan = start;
        let mut end_of_scan = self.end_of_duration.unwrap();
        while date >= scan && (self.finish.is_none() || scan < self.finish.unwrap()) {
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
    pub fn inc(&mut self) -> Res<()> {
        if self.start.is_none() {
            return Err("Cannot increment an unstarted date interval".into());
        }
        self.stabilize(None, false)?;
        let dur = match self.duration {
            Some(d) => d,
            None => return Err("Cannot increment a date interval without a duration".into()),
        };
        let nx = self.next.unwrap();
        if self.finish.is_some() && nx >= self.finish.unwrap() {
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
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    End,
    Slash,
    Dash,
    Dot,
    Date(Date, (bool, bool, bool)),
    Int(i32),
    Month(u32),
    Wday(u32),
    Word(String),
    Unknown(String),
}

struct Lexer {
    s: Vec<char>,
    pos: usize,
    cache: Option<Tok>,
}

fn month_of(t: &str) -> Option<u32> {
    let names = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let full = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    for i in 0..12 {
        if t == names[i] || t == full[i] || t == format!("{}", i) {
            return Some(i as u32 + 1);
        }
    }
    None
}
fn wday_of(t: &str) -> Option<u32> {
    let names = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    let full = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
    for i in 0..7 {
        if t == names[i] || t == full[i] || t == format!("{}", i) {
            return Some(i as u32);
        }
    }
    None
}

impl Lexer {
    fn next(&mut self) -> Res<Tok> {
        if let Some(t) = self.cache.take() {
            return Ok(t);
        }
        while self.pos < self.s.len() && self.s[self.pos].is_whitespace() {
            self.pos += 1;
        }
        if self.pos >= self.s.len() {
            return Ok(Tok::End);
        }
        match self.s[self.pos] {
            '/' => {
                self.pos += 1;
                return Ok(Tok::Slash);
            }
            '-' => {
                self.pos += 1;
                return Ok(Tok::Dash);
            }
            '.' => {
                self.pos += 1;
                return Ok(Tok::Dot);
            }
            _ => {}
        }
        if self.s[self.pos].is_ascii_digit() {
            let mut i = self.pos;
            while i < self.s.len() && !self.s[i].is_whitespace() {
                i += 1;
            }
            let pd: String = self.s[self.pos..i].iter().collect();
            match parse_date_traits(&pd) {
                Ok((d, tr)) => {
                    self.pos = i;
                    return Ok(Tok::Date(d, tr));
                }
                Err(e) => {
                    if pd.contains('/') || pd.contains('-') || pd.contains('.') {
                        return Err(e);
                    }
                }
            }
        }
        let alnum = self.s[self.pos].is_alphanumeric();
        let mut term = String::new();
        while self.pos < self.s.len() && !self.s[self.pos].is_whitespace() && self.s[self.pos].is_alphanumeric() == alnum {
            term.push(self.s[self.pos]);
            self.pos += 1;
        }
        if term.is_empty() {
            return Err(format!("Invalid char '{}'", self.s[self.pos]));
        }
        let c0 = term.chars().next().unwrap();
        if c0.is_ascii_digit() {
            return Ok(Tok::Int(term.parse::<u16>().map_err(|_| "bad lexical cast: source type value could not be interpreted as target".to_string())? as i32));
        } else if c0.is_alphabetic() {
            let t = term.to_lowercase();
            if let Some(m) = month_of(&t) {
                return Ok(Tok::Month(m));
            }
            if let Some(w) = wday_of(&t) {
                return Ok(Tok::Wday(w));
            }
            let known = [
                "ago", "hence", "from", "since", "to", "until", "in", "this", "next", "last", "every", "today", "tomorrow", "yesterday", "yday", "year",
                "quarter", "month", "week", "day", "yearly", "quarterly", "bimonthly", "monthly", "biweekly", "weekly", "daily", "years", "quarters",
                "months", "weeks", "days",
            ];
            if known.contains(&t.as_str()) {
                let t = if t == "yday" { "yesterday".to_string() } else if t == "since" { "from".to_string() } else if t == "until" { "to".to_string() } else { t };
                return Ok(Tok::Word(t));
            }
            return Ok(Tok::Unknown(term));
        }
        Err(format!("Invalid char '{}'", c0))
    }
    fn peek(&mut self) -> Res<Tok> {
        if self.cache.is_none() {
            let t = self.next()?;
            self.cache = Some(t);
        }
        Ok(self.cache.clone().unwrap())
    }
}

fn tok_desc(t: &Tok) -> String {
    match t {
        Tok::Slash => "/".into(),
        Tok::Dash => "-".into(),
        Tok::Dot => ".".into(),
        Tok::Date(d, _) => format_date_written(*d),
        Tok::Int(i) => format!("{}", i),
        Tok::Month(m) => MONTHS_FULL[(*m - 1) as usize].to_lowercase().chars().take(3).collect::<String>(),
        Tok::Wday(w) => DAYS[*w as usize].to_lowercase(),
        Tok::Word(w) => w.clone(),
        Tok::Unknown(w) => w.clone(),
        Tok::End => String::new(),
    }
}

fn unexpected(t: &Tok) -> String {
    match t {
        Tok::End => "Unexpected end of expression".to_string(),
        _ => format!("Unexpected date period token '{}'", tok_desc(t)),
    }
}

fn determine_when(lex: &mut Lexer, tok: &mut Tok, spec: &mut DateSpec) -> Res<()> {
    let today = EPOCH.with(|e| e.borrow().map(|x| x.date)).unwrap_or_else(current_date);
    match tok.clone() {
        Tok::Date(d, tr) => {
            *spec = DateSpec::default();
            if tr.0 {
                spec.year = Some(d.year());
            }
            if tr.1 {
                spec.month = Some(d.month());
            }
            if tr.2 {
                spec.day = Some(d.day());
            }
        }
        Tok::Int(amount) => {
            let nt = lex.peek()?;
            let mut adjust = 0;
            let unit = if let Tok::Word(w) = &nt { w.clone() } else { String::new() };
            let units = ["year", "years", "quarter", "quarters", "month", "months", "week", "weeks", "day", "days"];
            if units.contains(&unit.as_str()) {
                lex.next()?;
                *tok = lex.next()?;
                match tok {
                    Tok::Word(w) if w == "ago" => adjust = -1,
                    Tok::Word(w) if w == "hence" => adjust = 1,
                    _ => return Err(unexpected(tok)),
                }
                let mut when = today;
                match unit.as_str() {
                    "year" | "years" => when = when.add_years(amount * adjust),
                    "quarter" | "quarters" => when = when.add_months(amount * 3 * adjust),
                    "month" | "months" => when = when.add_months(amount * adjust),
                    "week" | "weeks" => when = when.add_days(7 * amount * adjust),
                    _ => when = when.add_days(amount * adjust),
                }
                *spec = DateSpec::from_date(when);
            } else if amount > 31 {
                spec.year = Some(amount);
            } else {
                spec.day = Some(amount as u32);
            }
        }
        Tok::Word(w) if w == "this" || w == "next" || w == "last" => {
            let adjust: i32 = if w == "next" { 1 } else if w == "last" { -1 } else { 0 };
            *tok = lex.next()?;
            match tok.clone() {
                Tok::Month(m) => {
                    let temp = Date::new(today.year(), m, 1).add_years(adjust);
                    *spec = DateSpec { year: Some(temp.year()), month: Some(temp.month()), ..Default::default() };
                }
                Tok::Wday(wd) => {
                    let mut temp = Duration::find_nearest(today, Quantum::Weeks);
                    while temp.dow() != wd {
                        temp = temp.add_days(1);
                    }
                    temp = temp.add_days(7 * adjust);
                    *spec = DateSpec::from_date(temp);
                }
                Tok::Word(u) if u == "year" => {
                    let t = today.add_years(adjust);
                    *spec = DateSpec { year: Some(t.year()), ..Default::default() };
                }
                Tok::Word(u) if u == "quarter" => {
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
                Tok::Word(u) if u == "week" => {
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
                Tok::Word(u) if u == "day" => {
                    *spec = DateSpec::from_date(today.add_days(adjust));
                }
                _ => {
                    let t = today.add_months(adjust);
                    *spec = DateSpec { year: Some(t.year()), month: Some(t.month()), ..Default::default() };
                }
            }
        }
        Tok::Month(m) => {
            spec.month = Some(m);
            if let Tok::Int(y) = lex.peek()? {
                spec.year = Some(y);
            }
        }
        Tok::Wday(w) => spec.wday = Some(w),
        Tok::Word(w) if w == "today" => *spec = DateSpec::from_date(today),
        Tok::Word(w) if w == "tomorrow" => *spec = DateSpec::from_date(today.add_days(1)),
        Tok::Word(w) if w == "yesterday" => *spec = DateSpec::from_date(today.add_days(-1)),
        t => return Err(unexpected(&t)),
    }
    Ok(())
}

pub fn parse_period(s: &str) -> Res<Interval> {
    let mut lex = Lexer { s: s.chars().collect(), pos: 0, cache: None };
    let mut since: Option<DateSpec> = None;
    let mut until: Option<DateSpec> = None;
    let mut incl: Option<DateSpec> = None;
    let mut period = Interval::default();
    let today = EPOCH.with(|e| e.borrow().map(|x| x.date)).unwrap_or_else(current_date);
    let mut end_inclusive = false;
    loop {
        let mut tok = lex.next()?;
        match tok.clone() {
            Tok::End => break,
            Tok::Date(..) | Tok::Int(_) | Tok::Month(_) | Tok::Wday(_) => {
                let mut sp = incl.unwrap_or_default();
                determine_when(&mut lex, &mut tok, &mut sp)?;
                incl = Some(sp);
            }
            Tok::Dash => {
                if let Some(inc) = incl {
                    since = Some(inc);
                    let mut u = DateSpec::default();
                    incl = None;
                    tok = lex.next()?;
                    determine_when(&mut lex, &mut tok, &mut u)?;
                    until = Some(u);
                    end_inclusive = true;
                } else {
                    return Err(unexpected(&tok));
                }
            }
            Tok::Word(w) => match w.as_str() {
                "from" => {
                    if since.is_some() {
                        return Err(unexpected(&tok));
                    }
                    let mut sp = DateSpec::default();
                    tok = lex.next()?;
                    determine_when(&mut lex, &mut tok, &mut sp)?;
                    since = Some(sp);
                }
                "to" => {
                    if until.is_some() {
                        return Err(unexpected(&tok));
                    }
                    let mut sp = DateSpec::default();
                    tok = lex.next()?;
                    determine_when(&mut lex, &mut tok, &mut sp)?;
                    until = Some(sp);
                }
                "in" => {
                    if incl.is_some() {
                        return Err(unexpected(&tok));
                    }
                    let mut sp = DateSpec::default();
                    tok = lex.next()?;
                    determine_when(&mut lex, &mut tok, &mut sp)?;
                    incl = Some(sp);
                }
                "this" | "next" | "last" => {
                    let mut adjust: i32 = if w == "next" { 1 } else if w == "last" { -1 } else { 0 };
                    tok = lex.next()?;
                    match tok.clone() {
                        Tok::Int(amount) => {
                            let mut base = today;
                            let mut end = today;
                            if adjust == 0 {
                                adjust = 1;
                            }
                            tok = lex.next()?;
                            match &tok {
                                Tok::Word(u) if u == "years" => base = base.add_years(amount * adjust),
                                Tok::Word(u) if u == "quarters" => base = base.add_months(amount * adjust * 3),
                                Tok::Word(u) if u == "months" => base = base.add_months(amount * adjust),
                                Tok::Word(u) if u == "weeks" => base = base.add_days(7 * amount * adjust),
                                Tok::Word(u) if u == "days" => base = base.add_days(amount * adjust),
                                t => return Err(unexpected(t)),
                            }
                            if adjust >= 0 {
                                std::mem::swap(&mut base, &mut end);
                            }
                            since = Some(DateSpec::from_date(base));
                            until = Some(DateSpec::from_date(end));
                        }
                        Tok::Month(m) => {
                            let temp = Date::new(today.year(), m, 1).add_years(adjust);
                            incl = Some(DateSpec { year: Some(temp.year()), month: Some(temp.month()), ..Default::default() });
                        }
                        Tok::Wday(wd) => {
                            let mut temp = Duration::find_nearest(today, Quantum::Weeks);
                            while temp.dow() != wd {
                                temp = temp.add_days(1);
                            }
                            temp = temp.add_days(7 * adjust);
                            incl = Some(DateSpec::from_date(temp));
                        }
                        Tok::Word(u) if u == "year" => {
                            let t = today.add_years(adjust);
                            incl = Some(DateSpec { year: Some(t.year()), ..Default::default() });
                        }
                        Tok::Word(u) if u == "quarter" => {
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
                        Tok::Word(u) if u == "week" => {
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
                        Tok::Word(u) if u == "day" => {
                            incl = Some(DateSpec::from_date(today.add_days(adjust)));
                        }
                        _ => {
                            let t = today.add_months(adjust);
                            incl = Some(DateSpec { year: Some(t.year()), month: Some(t.month()), ..Default::default() });
                        }
                    }
                }
                "today" => incl = Some(DateSpec::from_date(today)),
                "tomorrow" => incl = Some(DateSpec::from_date(today.add_days(1))),
                "yesterday" => incl = Some(DateSpec::from_date(today.add_days(-1))),
                "every" => {
                    tok = lex.next()?;
                    if let Tok::Int(q) = tok.clone() {
                        tok = lex.next()?;
                        let qu = match &tok {
                            Tok::Word(u) if u == "years" => Quantum::Years,
                            Tok::Word(u) if u == "quarters" => Quantum::Quarters,
                            Tok::Word(u) if u == "months" => Quantum::Months,
                            Tok::Word(u) if u == "weeks" => Quantum::Weeks,
                            Tok::Word(u) if u == "days" => Quantum::Days,
                            t => return Err(unexpected(t)),
                        };
                        period.duration = Some(Duration { q: qu, len: q });
                    } else {
                        let qu = match &tok {
                            Tok::Word(u) if u == "year" => Quantum::Years,
                            Tok::Word(u) if u == "quarter" => Quantum::Quarters,
                            Tok::Word(u) if u == "month" => Quantum::Months,
                            Tok::Word(u) if u == "week" => Quantum::Weeks,
                            Tok::Word(u) if u == "day" => Quantum::Days,
                            t => return Err(unexpected(t)),
                        };
                        period.duration = Some(Duration { q: qu, len: 1 });
                    }
                }
                "yearly" => period.duration = Some(Duration { q: Quantum::Years, len: 1 }),
                "quarterly" => period.duration = Some(Duration { q: Quantum::Quarters, len: 1 }),
                "bimonthly" => period.duration = Some(Duration { q: Quantum::Months, len: 2 }),
                "monthly" => period.duration = Some(Duration { q: Quantum::Months, len: 1 }),
                "biweekly" => period.duration = Some(Duration { q: Quantum::Weeks, len: 2 }),
                "weekly" => period.duration = Some(Duration { q: Quantum::Weeks, len: 1 }),
                "daily" => period.duration = Some(Duration { q: Quantum::Days, len: 1 }),
                _ => return Err(unexpected(&tok)),
            },
            t => return Err(unexpected(&t)),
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
