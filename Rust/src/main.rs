use lab1::*;
use std::{collections::HashMap, fs, io::Write};
#[derive(Default)]
struct Store {
    kind: Option<char>,
    m: Array<String>,
    f: List<String, false>,
    l: List<String, true>,
    s: Stack<String>,
    q: Queue<String>,
    t: CompleteTree<String>,
}
fn show<'a>(it: impl Iterator<Item = &'a String>) -> String {
    format!("[{}]", it.cloned().collect::<Vec<_>>().join(" "))
}
fn truth(b: bool) -> String {
    b.to_string().to_uppercase()
}
fn list<const D: bool>(l: &mut List<String, D>, op: &str, x: String, y: String) -> Option<String> {
    match op {
        "PRINT" => return Some(show(l.iter())),
        "REVERSE" => return Some(show(l.iter().collect::<Vec<_>>().into_iter().rev())),
        "GET" => return l.at(x.parse().ok()?).cloned(),
        "FIND" => return Some(l.find(&x).map_or("-1".into(), |i| i.to_string())),
        "DELHEAD" => return l.erase(0),
        "DELTAIL" => return l.erase(l.size().checked_sub(1)?),
        "DEL" => return l.remove(&x, 0),
        "DELBEFORE" => return l.remove(&x, -1),
        "DELAFTER" => return l.remove(&x, 1),
        "PUSH" | "PUSHTAIL" => l.push(x.clone()),
        "PUSHHEAD" => l.insert(0, x.clone())?,
        "PUSHBEFORE" | "PUSHAFTER" => {
            l.relative(&x, op == "PUSHAFTER", y.clone())?;
            return Some(y);
        }
        _ => return None,
    }
    Some(x)
}
fn execute(db: &mut HashMap<String, Store>, query: &str) -> Option<(String, bool)> {
    let a: Vec<_> = query.split_whitespace().collect();
    let st = db.entry(a.get(1)?.to_string()).or_default();
    let (k, op) = match a[0] {
        "PRINT" => (st.kind?, "PRINT"),
        "ISMEMBER" => ('T', "GET"),
        cmd => (cmd.chars().next()?, cmd.get(1..)?),
    };
    if !"MFLQST".contains(k) || *st.kind.get_or_insert(k) != k {
        return None;
    }
    let count = match op {
        "CREATE" | "PRINT" | "POP" | "REVERSE" | "DELTAIL" | "DELHEAD" | "LEN" | "COMPLETE" => 2,
        "GET" if k == 'S' || k == 'Q' => 2,
        "INSERT" if k == 'M' => 4,
        "PUSHBEFORE" | "PUSHAFTER" | "SET" => 4,
        _ => 3,
    };
    if a.len() != count {
        return None;
    }
    let x = a.get(2).unwrap_or(&"").to_string();
    let y = a.get(3).unwrap_or(&"").to_string();
    let changed = !matches!(
        op,
        "PRINT" | "GET" | "FIND" | "LEN" | "REVERSE" | "COMPLETE"
    );
    let res = match (k, op) {
        (_, "CREATE") => "OK".into(),
        ('M', "PRINT") => show(st.m.slice().iter()),
        ('M', "LEN") => st.m.size().to_string(),
        ('M', "PUSH") => {
            st.m.push(x.clone());
            x
        }
        ('M', "INSERT") => {
            st.m.insert(x.parse().ok()?, y.clone())?;
            y
        }
        ('M', "SET") => {
            *st.m.at(x.parse().ok()?)? = y.clone();
            y
        }
        ('M', "DEL") => st.m.erase(x.parse().ok()?)?,
        ('M', "GET") => st.m.at(x.parse().ok()?)?.clone(),
        ('F', _) => list(&mut st.f, op, x, y)?,
        ('L', _) => list(&mut st.l, op, x, y)?,
        ('S', "PUSH") => {
            st.s.push(x.clone());
            x
        }
        ('S', "POP") => st.s.pop()?,
        ('S', "GET") => st.s.front()?.clone(),
        ('S', "PRINT") => show(st.s.iter()),
        ('Q', "PUSH") => {
            st.q.push(x.clone());
            x
        }
        ('Q', "POP") => st.q.pop()?,
        ('Q', "GET") => st.q.front()?.clone(),
        ('Q', "PRINT") => show(st.q.iter()),
        ('T', "INSERT") => {
            st.t.insert(x.clone());
            x
        }
        ('T', "GET") => truth(st.t.contains(&x)),
        ('T', "COMPLETE") => truth(st.t.complete()),
        ('T', "PRINT") => show(st.t.iter()),
        _ => return None,
    };
    Some((res, changed))
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 5 || a[1] != "--file" || a[3] != "--query" || a[4].contains(['\r', '\n']) {
        return Err("--file path --query command".into());
    }
    let mut db = HashMap::new();
    if std::path::Path::new(&a[2]).try_exists()? {
        for line in fs::read_to_string(&a[2])?.lines() {
            execute(&mut db, line).ok_or("damaged file")?;
        }
    }
    let (result, changed) = execute(&mut db, &a[4]).ok_or("invalid query or missing element")?;
    if changed {
        writeln!(
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&a[2])?,
            "{}",
            a[4]
        )?
    }
    println!("{result}");
    Ok(())
}
