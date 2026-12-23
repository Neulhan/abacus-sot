// Journal directives: account, alias, payee, commodity, define, include, Y, P, ... (textual_directives.cc)
use crate::amount::*;
use crate::journal::*;
use crate::times::*;

impl Journal {
    /// Handle one directive line `line` (first char `c`, directive word `word`, argument text `arg`,
    /// indented sub-lines `subs`). `lines` is the whole file, `i` the index of the directive line,
    /// `j` the index of the next unconsumed line (set it past what the directive consumed).
    /// Returns Some(message) for an error ("While parsing file ..., line N:" prefix is added by the caller).
    pub fn handle_directive(
        &mut self,
        line: &str,
        c: char,
        word: &str,
        arg: &str,
        subs: &[&str],
        lines: &[&str],
        i: usize,
        j: &mut usize,
        path: &str,
        depth: usize,
    ) -> Option<String> {
            let mut err: Option<String> = None;
            let need = |a: &str| -> Option<String> {
                if a.is_empty() {
                    Some(format!("Directive '{}' requires an argument", word))
                } else {
                    None
                }
            };
            match word {
                "account" => {
                    err = need(arg);
                    if err.is_none() {
                        let name = self.expand_alias(arg.split(";").next().unwrap().trim());
                        self.find_account(&name, true);
                        for s in subs {
                            let t = s.trim();
                            if let Some(rest) = t.strip_prefix("alias ") {
                                let _ = rest;
                            }
                        }
                    }
                }
                "alias" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Some(p) = arg.find('=') {
                            self.aliases.push((arg[..p].trim().to_string(), arg[p + 1..].trim().to_string()));
                        }
                    }
                }
                "payee" => {
                    err = need(arg);
                    if err.is_none() {
                        self.payees_declared.push(arg.to_string());
                    }
                }
                "commodity" => {
                    err = need(arg);
                    if err.is_none() {
                        let mut sym = arg.to_string();
                        if let Ok((a, _)) = Amount::parse(arg, PARSE_SOFT_FAIL) {
                            if a.has_commodity() {
                                sym = comm_base_symbol(a.comm);
                            }
                        }
                        let sym = sym.trim_matches('"').to_string();
                        let id = find_or_create_comm(&sym);
                        for (k, s) in subs.iter().enumerate() {
                            let t = s.trim();
                            if t.is_empty() {
                                break;
                            }
                            let (kw, a) = match t.find(|c: char| c == ' ' || c == '\t') {
                                Some(p) => (&t[..p], t[p..].trim_start()),
                                None => (t, ""),
                            };
                            if let Err(crate::err::Failure::Msg(m)) = crate::commodity::apply_commodity_subdirective(id, kw, a) {
                                // the error belongs to the sub-directive's own line
                                let msg = m.trim_start_matches("Error: ").trim_end().to_string();
                                self.errors.push(format!("While parsing file \"{}\", line {}:\nError: {}\n", path, i + 2 + k, msg));
                                break;
                            }
                        }
                        self.commodities_declared.push(sym);
                    }
                }
                "define" | "def" => {
                    err = need(arg);
                }
                "include" => {
                    err = need(arg);
                    if err.is_none() && depth < 20 {
                        let base = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_default();
                        let target = if arg.starts_with('/') { std::path::PathBuf::from(arg) } else { base.join(arg) };
                        match std::fs::read(&target) {
                            Ok(bytes) => {
                                let t = String::from_utf8_lossy(&bytes).to_string();
                                let p = target.to_string_lossy().to_string();
                                self.parse_file_text(&t, &p, depth + 1);
                            }
                            Err(_) => {
                                err = Some(format!("File to include was not found: {}", target.to_string_lossy()));
                            }
                        }
                    }
                }
                "year" | "Y" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Ok(y) = arg.parse::<i32>() {
                            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                        }
                    }
                }
                "P" => {
                    err = need(arg);
                    if err.is_none() {
                        if let Err(m) = self.parse_price(arg) {
                            err = Some(m);
                        }
                    }
                }
                "end" | "apply" | "tag" | "bucket" | "check" | "assert" | "N" | "D" | "comment" | "test" | "value" | "expr" | "eval" | "python" | "import" | "exchange" => {
                    if word == "D" && c == 'D' {
                        match Amount::parse(arg, 0) {
                            Ok((a, _)) => {
                                let _ = crate::commodity::set_default_commodity(&a);
                            }
                            Err(m) => err = Some(m),
                        }
                    }
                    if word == "comment" {
                        // skip to "end comment"
                        let mut k = i + 1;
                        while k < lines.len() && lines[k].trim() != "end comment" {
                            k += 1;
                        }
                        *j = k + 1;
                    }
                }
                _ if arg.is_empty() && {
                    let p = word.strip_prefix('@').or_else(|| word.strip_prefix('!')).unwrap_or(word);
                    !matches!(p, "comment" | "end" | "python" | "test") && !p.starts_with('Y') && !p.is_empty()
                } =>
                {
                    let p = word.strip_prefix('@').or_else(|| word.strip_prefix('!')).unwrap_or(word);
                    err = Some(format!("Directive '{}' requires an argument", p));
                }
                _ => {
                    if line.starts_with('Y') && line.len() > 1 && line[1..].trim().chars().all(|c| c.is_ascii_digit()) {
                        if let Ok(y) = line[1..].trim().parse::<i32>() {
                            YEAR_DIRECTIVE.with(|v| *v.borrow_mut() = Some(y));
                        }
                    } else if line.starts_with('P') {
                        if let Err(m) = self.parse_price(line[1..].trim()) {
                            err = Some(m);
                        }
                    } else if matches!(c, 'A' | 'C' | 'D' | 'N' | 'Y') {
                    } else {
                        err = Some(format!("Unrecognized source line '{}'", line));
                    }
                }
            }
        err
    }
}
