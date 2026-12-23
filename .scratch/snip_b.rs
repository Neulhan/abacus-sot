/// The last of date/aux_date/payee/account/amount/total met reading the expression left to right.
fn principal(n: &Node, ident: &mut Ident) {
    let cs: Vec<char> = n.text().chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' || c == '\'' {
            i += 1;
            while i < cs.len() && cs[i] != c {
                i += 1;
            }
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let st = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            let name: String = cs[st..i].iter().collect();
            match name.as_str() {
                "date" | "aux_date" => *ident = Ident::Date,
                "payee" => *ident = Ident::Payee,
                "account" => *ident = Ident::Account,
                "amount" => *ident = Ident::Amount,
                "total" => *ident = Ident::Total,
                _ => {}
            }
        } else {
            i += 1;
        }
    }
}

