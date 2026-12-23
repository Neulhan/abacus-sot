// Tiny backtracking regular expression engine (Perl-like subset), case-insensitive option.

#[derive(Debug, Clone)]
enum Node {
    Char(char),
    Any,
    Class(Vec<(char, char)>, bool),
    Start,
    End,
    WordB,
    Group(Box<Node>),
    Alt(Vec<Vec<Node>>),
    Repeat(Box<Node>, usize, usize, bool),
    NonCapGroup(Box<Node>),
}

#[derive(Debug, Clone)]
pub struct Regex {
    src: String,
    prog: Node,
    icase: bool,
}

struct P<'a> {
    c: &'a [char],
    i: usize,
}

fn class_escape(c: char) -> Option<(Vec<(char, char)>, bool)> {
    match c {
        'd' => Some((vec![('0', '9')], false)),
        'D' => Some((vec![('0', '9')], true)),
        'w' => Some((vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], false)),
        'W' => Some((vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], true)),
        's' => Some((vec![(' ', ' '), ('\t', '\r')], false)),
        'S' => Some((vec![(' ', ' '), ('\t', '\r')], true)),
        _ => None,
    }
}

impl<'a> P<'a> {
    fn alt(&mut self) -> Result<Node, String> {
        let mut alts = vec![self.seq()?];
        while self.i < self.c.len() && self.c[self.i] == '|' {
            self.i += 1;
            alts.push(self.seq()?);
        }
        if alts.len() == 1 {
            Ok(Node::NonCapGroup(Box::new(Node::Alt(alts))))
        } else {
            Ok(Node::Alt(alts))
        }
    }
    fn seq(&mut self) -> Result<Vec<Node>, String> {
        let mut v = vec![];
        while self.i < self.c.len() && self.c[self.i] != '|' && self.c[self.i] != ')' {
            let atom = self.atom()?;
            let atom = self.quant(atom)?;
            v.push(atom);
        }
        Ok(v)
    }
    fn quant(&mut self, a: Node) -> Result<Node, String> {
        let mut a = a;
        loop {
            if self.i >= self.c.len() {
                break;
            }
            let (min, max) = match self.c[self.i] {
                '*' => (0, usize::MAX),
                '+' => (1, usize::MAX),
                '?' => (0, 1),
                '{' => {
                    let mut j = self.i + 1;
                    let mut s = String::new();
                    while j < self.c.len() && self.c[j] != '}' {
                        s.push(self.c[j]);
                        j += 1;
                    }
                    if j >= self.c.len() {
                        break;
                    }
                    let parts: Vec<&str> = s.split(',').collect();
                    let mn = parts[0].trim().parse::<usize>();
                    if mn.is_err() {
                        break;
                    }
                    let mn = mn.unwrap();
                    let mx = if parts.len() == 1 {
                        mn
                    } else if parts[1].trim().is_empty() {
                        usize::MAX
                    } else {
                        match parts[1].trim().parse::<usize>() {
                            Ok(x) => x,
                            Err(_) => break,
                        }
                    };
                    self.i = j;
                    (mn, mx)
                }
                _ => break,
            };
            self.i += 1;
            let mut greedy = true;
            if self.i < self.c.len() && self.c[self.i] == '?' {
                greedy = false;
                self.i += 1;
            }
            a = Node::Repeat(Box::new(a), min, max, greedy);
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<Node, String> {
        let ch = self.c[self.i];
        self.i += 1;
        match ch {
            '.' => Ok(Node::Any),
            '^' => Ok(Node::Start),
            '$' => Ok(Node::End),
            '(' => {
                if self.i + 1 < self.c.len() && self.c[self.i] == '?' && self.c[self.i + 1] == ':' {
                    self.i += 2;
                }
                let inner = self.alt()?;
                if self.i >= self.c.len() || self.c[self.i] != ')' {
                    return Err("Missing ')'".into());
                }
                self.i += 1;
                Ok(Node::Group(Box::new(inner)))
            }
            '[' => {
                let mut neg = false;
                if self.i < self.c.len() && self.c[self.i] == '^' {
                    neg = true;
                    self.i += 1;
                }
                let mut ranges = vec![];
                let mut first = true;
                loop {
                    if self.i >= self.c.len() {
                        return Err("Unmatched [".into());
                    }
                    let c = self.c[self.i];
                    if c == ']' && !first {
                        self.i += 1;
                        break;
                    }
                    first = false;
                    self.i += 1;
                    let mut lo = c;
                    if c == '\\' && self.i < self.c.len() {
                        let e = self.c[self.i];
                        self.i += 1;
                        if let Some((r, n)) = class_escape(e) {
                            if !n {
                                ranges.extend(r);
                            }
                            continue;
                        }
                        lo = match e {
                            'n' => '\n',
                            't' => '\t',
                            o => o,
                        };
                    } else if c == '[' && self.i < self.c.len() && self.c[self.i] == ':' {
                        let mut j = self.i + 1;
                        let mut name = String::new();
                        while j < self.c.len() && self.c[j] != ':' {
                            name.push(self.c[j]);
                            j += 1;
                        }
                        if j + 1 < self.c.len() && self.c[j + 1] == ']' {
                            self.i = j + 2;
                            match name.as_str() {
                                "alpha" => ranges.extend([('a', 'z'), ('A', 'Z')]),
                                "digit" => ranges.push(('0', '9')),
                                "alnum" => ranges.extend([('a', 'z'), ('A', 'Z'), ('0', '9')]),
                                "upper" => ranges.push(('A', 'Z')),
                                "lower" => ranges.push(('a', 'z')),
                                "space" => ranges.extend([(' ', ' '), ('\t', '\r')]),
                                "punct" => ranges.extend([('!', '/'), (':', '@'), ('[', '`'), ('{', '~')]),
                                _ => {}
                            }
                            continue;
                        }
                    }
                    if self.i + 1 < self.c.len() && self.c[self.i] == '-' && self.c[self.i + 1] != ']' {
                        let hi = self.c[self.i + 1];
                        self.i += 2;
                        ranges.push((lo, hi));
                    } else {
                        ranges.push((lo, lo));
                    }
                }
                Ok(Node::Class(ranges, neg))
            }
            '\\' => {
                if self.i >= self.c.len() {
                    return Err("Incomplete escape sequence found.  The error occurred while parsing the regular expression: '\\>>>HERE>>>'.".into());
                }
                let e = self.c[self.i];
                self.i += 1;
                if let Some((r, n)) = class_escape(e) {
                    return Ok(Node::Class(r, n));
                }
                match e {
                    'b' | '<' | '>' => Ok(Node::WordB),
                    'n' => Ok(Node::Char('\n')),
                    't' => Ok(Node::Char('\t')),
                    o => Ok(Node::Char(o)),
                }
            }
            '*' | '+' | '?' => Err(format!("The repeat operator \"{}\" cannot start a regular expression.", ch)),
            c => Ok(Node::Char(c)),
        }
    }
}

impl Regex {
    pub fn new(pat: &str, icase: bool) -> Result<Regex, String> {
        let cs: Vec<char> = pat.chars().collect();
        let mut p = P { c: &cs, i: 0 };
        let n = p.alt()?;
        if p.i < cs.len() {
            return Err("Unmatched ) or \\)".into());
        }
        Ok(Regex { src: pat.to_string(), prog: n, icase })
    }

    pub fn source(&self) -> &str {
        &self.src
    }

    pub fn is_match(&self, s: &str) -> bool {
        let cs: Vec<char> = s.chars().collect();
        for st in 0..=cs.len() {
            if self.m(&self.prog, &cs, st, &mut |_| true) {
                return true;
            }
        }
        false
    }

    fn eqc(&self, a: char, b: char) -> bool {
        if self.icase {
            a == b || a.to_lowercase().eq(b.to_lowercase())
        } else {
            a == b
        }
    }

    fn m(&self, n: &Node, s: &[char], i: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        match n {
            Node::Char(c) => i < s.len() && self.eqc(s[i], *c) && k(i + 1),
            Node::Any => i < s.len() && s[i] != '\n' && k(i + 1),
            Node::Class(r, neg) => {
                if i >= s.len() {
                    return false;
                }
                let c = s[i];
                let mut hit = r.iter().any(|(lo, hi)| c >= *lo && c <= *hi);
                if !hit && self.icase {
                    let lc = c.to_lowercase().next().unwrap_or(c);
                    let uc = c.to_uppercase().next().unwrap_or(c);
                    hit = r.iter().any(|(lo, hi)| (lc >= *lo && lc <= *hi) || (uc >= *lo && uc <= *hi));
                }
                hit != *neg && k(i + 1)
            }
            Node::Start => i == 0 && k(i),
            Node::End => i == s.len() && k(i),
            Node::WordB => {
                let w = |c: char| c.is_alphanumeric() || c == '_';
                let a = i > 0 && w(s[i - 1]);
                let b = i < s.len() && w(s[i]);
                a != b && k(i)
            }
            Node::Group(inner) | Node::NonCapGroup(inner) => self.m(inner, s, i, k),
            Node::Alt(alts) => {
                for a in alts {
                    if self.seq(a, 0, s, i, k) {
                        return true;
                    }
                }
                false
            }
            Node::Repeat(inner, min, max, greedy) => self.rep(inner, *min, *max, *greedy, 0, s, i, k),
        }
    }

    fn seq(&self, v: &[Node], idx: usize, s: &[char], i: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        if idx == v.len() {
            return k(i);
        }
        self.m(&v[idx], s, i, &mut |j| self.seq(v, idx + 1, s, j, k))
    }

    #[allow(clippy::too_many_arguments)]
    fn rep(&self, n: &Node, min: usize, max: usize, greedy: bool, cnt: usize, s: &[char], i: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        if greedy {
            if cnt < max {
                let r = self.m(n, s, i, &mut |j| {
                    if j == i && cnt >= min {
                        return false;
                    }
                    self.rep(n, min, max, greedy, cnt + 1, s, j, k)
                });
                if r {
                    return true;
                }
            }
            cnt >= min && k(i)
        } else {
            if cnt >= min && k(i) {
                return true;
            }
            cnt < max
                && self.m(n, s, i, &mut |j| {
                    if j == i && cnt >= min {
                        return false;
                    }
                    self.rep(n, min, max, greedy, cnt + 1, s, j, k)
                })
        }
    }
}
