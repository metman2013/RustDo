//! A small, read-only reader for SQLite database files, in plain Rust, so a file can be
//! read where the SQLite library isn't available (the web app, and Android, where it
//! isn't built in). It reads the rows of one table: enough for Microsoft Sticky Notes'
//! `plum.sqlite`. Only the main file is read: changes still in a `-wal` file next to it
//! aren't seen (closing the app that writes it usually moves them into the main file).
//!
//! The format: <https://www.sqlite.org/fileformat2.html>.

/// One value in a row.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

/// A table's column names and rows.
#[derive(Debug, Default)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

const HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Whether the bytes look like an SQLite database.
pub fn is_sqlite(bytes: &[u8]) -> bool {
    bytes.starts_with(HEADER)
}

struct Db<'a> {
    bytes: &'a [u8],
    page_size: usize,
    usable: usize,
    encoding: u32,
}

/// Reads every row of the table `name` (matched ignoring case).
pub fn read_table(bytes: &[u8], name: &str) -> Result<Table, String> {
    if !is_sqlite(bytes) || bytes.len() < 100 {
        return Err("not an SQLite database".into());
    }
    let page_size = match u16::from_be_bytes([bytes[16], bytes[17]]) {
        1 => 65536,
        n if n >= 512 && n.is_power_of_two() => n as usize,
        _ => return Err("not an SQLite database".into()),
    };
    let usable = page_size - bytes[20] as usize;
    let encoding = u32::from_be_bytes([bytes[56], bytes[57], bytes[58], bytes[59]]);
    let db = Db { bytes, page_size, usable, encoding };

    // The schema table (page 1): type, name, tbl_name, rootpage, sql.
    let mut schema = Vec::new();
    db.walk(1, &mut schema, 0)?;
    let entry = schema
        .iter()
        .find(|(_, r)| {
            matches!(r.first(), Some(Value::Text(t)) if t == "table") && matches!(r.get(1), Some(Value::Text(n)) if n.eq_ignore_ascii_case(name))
        })
        .ok_or_else(|| format!("no table {name}"))?;
    let root = match entry.1.get(3) {
        Some(Value::Integer(p)) if *p > 0 => *p as usize,
        _ => return Err("damaged database".into()),
    };
    let sql = match entry.1.get(4) {
        Some(Value::Text(s)) => s.clone(),
        _ => String::new(),
    };
    let (columns, rowid_alias) = columns_of(&sql);

    let mut rows = Vec::new();
    db.walk(root, &mut rows, 0)?;
    let rows = rows
        .into_iter()
        .map(|(rowid, mut values)| {
            values.resize(columns.len().max(values.len()), Value::Null);
            // An INTEGER PRIMARY KEY column is the row id; the record holds NULL for it.
            if let Some(i) = rowid_alias {
                if values[i] == Value::Null {
                    values[i] = Value::Integer(rowid);
                }
            }
            values
        })
        .collect();
    Ok(Table { columns, rows })
}

impl Db<'_> {
    fn page(&self, n: usize) -> Result<&[u8], String> {
        let start = (n.checked_sub(1).ok_or("damaged database")?) * self.page_size;
        self.bytes.get(start..start + self.page_size).ok_or_else(|| "the file is cut short".to_string())
    }

    /// Every row in the table b-tree rooted at `page`, as (row id, values).
    fn walk(&self, page: usize, out: &mut Vec<(i64, Vec<Value>)>, depth: usize) -> Result<(), String> {
        if depth > 40 {
            return Err("damaged database".into());
        }
        let data = self.page(page)?;
        let h = if page == 1 { 100 } else { 0 };
        let kind = *data.get(h).ok_or("damaged database")?;
        let cells = u16::from_be_bytes([data[h + 3], data[h + 4]]) as usize;
        let header_len = if kind == 0x05 { 12 } else { 8 };
        let pointer = |i: usize| -> Result<usize, String> {
            let at = h + header_len + i * 2;
            let b = data.get(at..at + 2).ok_or("damaged database")?;
            Ok(u16::from_be_bytes([b[0], b[1]]) as usize)
        };
        match kind {
            // Interior: a child page per cell, then the right-most child.
            0x05 => {
                for i in 0..cells {
                    let at = pointer(i)?;
                    let b = data.get(at..at + 4).ok_or("damaged database")?;
                    let child = u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
                    self.walk(child, out, depth + 1)?;
                }
                let right = u32::from_be_bytes([data[h + 8], data[h + 9], data[h + 10], data[h + 11]]) as usize;
                self.walk(right, out, depth + 1)
            }
            // Leaf: the rows.
            0x0D => {
                for i in 0..cells {
                    let mut at = pointer(i)?;
                    let (size, n) = varint(data.get(at..).ok_or("damaged database")?);
                    at += n;
                    let (rowid, n) = varint(data.get(at..).ok_or("damaged database")?);
                    at += n;
                    let payload = self.payload(data, at, size as usize)?;
                    out.push((rowid as i64, self.record(&payload)?));
                }
                Ok(())
            }
            _ => Err("damaged database".into()),
        }
    }

    /// A cell's payload: the part on the page, then any overflow pages.
    fn payload(&self, data: &[u8], at: usize, size: usize) -> Result<Vec<u8>, String> {
        let u = self.usable;
        let max_local = u - 35;
        let local = if size <= max_local {
            size
        } else {
            let min_local = (u - 12) * 32 / 255 - 23;
            let k = min_local + (size - min_local) % (u - 4);
            if k <= max_local { k } else { min_local }
        };
        let mut out = data.get(at..at + local).ok_or("damaged database")?.to_vec();
        if local < size {
            let b = data.get(at + local..at + local + 4).ok_or("damaged database")?;
            let mut next = u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
            let mut hops = 0;
            while out.len() < size {
                if next == 0 || hops > self.bytes.len() / self.page_size {
                    return Err("damaged database".into());
                }
                let page = self.page(next)?;
                next = u32::from_be_bytes([page[0], page[1], page[2], page[3]]) as usize;
                let take = (size - out.len()).min(u - 4);
                out.extend_from_slice(&page[4..4 + take]);
                hops += 1;
            }
        }
        Ok(out)
    }

    /// A record: a header of column types, then the values.
    fn record(&self, payload: &[u8]) -> Result<Vec<Value>, String> {
        let (header_size, mut at) = varint(payload);
        let header_size = header_size as usize;
        let mut types = Vec::new();
        while at < header_size.min(payload.len()) {
            let (t, n) = varint(&payload[at..]);
            types.push(t);
            at += n;
        }
        let mut body = header_size;
        let mut values = Vec::with_capacity(types.len());
        for t in types {
            let len = match t {
                0 | 8 | 9 => 0,
                1..=4 => t as usize,
                5 => 6,
                6 | 7 => 8,
                t if t >= 12 => ((t - 12) / 2) as usize,
                _ => return Err("damaged database".into()),
            };
            let b = payload.get(body..body + len).ok_or("damaged database")?;
            body += len;
            values.push(match t {
                0 => Value::Null,
                8 => Value::Integer(0),
                9 => Value::Integer(1),
                1..=6 => {
                    // Big-endian two's complement, sign-extended.
                    let mut v: i64 = if b[0] & 0x80 != 0 { -1 } else { 0 };
                    for byte in b {
                        v = (v << 8) | *byte as i64;
                    }
                    Value::Integer(v)
                }
                7 => Value::Real(f64::from_be_bytes(b.try_into().unwrap())),
                t if t % 2 == 0 => Value::Blob(b.to_vec()),
                _ => Value::Text(self.text(b)),
            });
        }
        Ok(values)
    }

    fn text(&self, b: &[u8]) -> String {
        match self.encoding {
            2 | 3 => {
                let units: Vec<u16> = b
                    .chunks_exact(2)
                    .map(|c| if self.encoding == 2 { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
                    .collect();
                String::from_utf16_lossy(&units)
            }
            _ => String::from_utf8_lossy(b).into_owned(),
        }
    }
}

/// SQLite's variable-length integer: (value, bytes used).
fn varint(b: &[u8]) -> (u64, usize) {
    let mut v: u64 = 0;
    for (i, byte) in b.iter().enumerate().take(9) {
        if i == 8 {
            return ((v << 8) | *byte as u64, 9);
        }
        v = (v << 7) | (*byte & 0x7F) as u64;
        if byte & 0x80 == 0 {
            return (v, i + 1);
        }
    }
    (v, b.len().max(1))
}

/// The column names from a `CREATE TABLE` statement, and which one (if any) is an
/// `INTEGER PRIMARY KEY` (the row id).
fn columns_of(sql: &str) -> (Vec<String>, Option<usize>) {
    let (Some(open), Some(close)) = (sql.find('('), sql.rfind(')')) else {
        return (Vec::new(), None);
    };
    let inner = &sql[open + 1..close.max(open + 1)];
    // Split on commas outside brackets and quotes.
    let mut parts = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0);
    for (i, c) in inner.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q || (q == '[' && c == ']') => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => quote = Some(c),
            (None, '[') => quote = Some('['),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, ',') if depth == 0 => {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    let mut columns = Vec::new();
    let mut rowid = None;
    for part in parts {
        let part = part.trim();
        let first = part.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("").to_ascii_uppercase();
        if ["CONSTRAINT", "PRIMARY", "UNIQUE", "CHECK", "FOREIGN"].contains(&first.as_str()) {
            continue;
        }
        let (name, rest) = match part.chars().next() {
            Some(q @ ('"' | '`' | '[')) => {
                let end = if q == '[' { ']' } else { q };
                let after = &part[1..];
                let stop = after.find(end).unwrap_or(after.len());
                (after[..stop].to_string(), &after[(stop + 1).min(after.len())..])
            }
            _ => {
                let stop = part.find(char::is_whitespace).unwrap_or(part.len());
                (part[..stop].to_string(), &part[stop..])
            }
        };
        if name.is_empty() {
            continue;
        }
        let rest = rest.to_ascii_uppercase();
        let words: Vec<&str> = rest.split_whitespace().collect();
        if words.first() == Some(&"INTEGER") && rest.contains("PRIMARY KEY") {
            rowid = Some(columns.len());
        }
        columns.push(name);
    }
    (columns, rowid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_db(setup: &str, page_size: u32) -> Vec<u8> {
        let dir = std::env::temp_dir().join(format!("rustdo-sqlite-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.sqlite");
        {
            let db = rusqlite::Connection::open(&path).unwrap();
            db.execute_batch(&format!("PRAGMA page_size = {page_size}; {setup}")).unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        bytes
    }

    #[test]
    fn reads_rows_types_and_long_text() {
        let long = "word ".repeat(3000);
        let mut setup = String::from(
            "CREATE TABLE \"Note\" (\"Text\" TEXT, \"Theme\" varchar(20), Id TEXT PRIMARY KEY, n INTEGER, r REAL, b BLOB, CreatedAt INTEGER, UNIQUE(Id));",
        );
        for i in 0..400 {
            setup.push_str(&format!(
                "INSERT INTO Note VALUES ('note {i}', 'Green', 'id-{i}', {}, 1.5, x'00ff', 638000000000000000);",
                i as i64 * 1_000_003 - 7
            ));
        }
        setup.push_str(&format!("INSERT INTO Note VALUES ('{long}', NULL, 'big', -1, 0, NULL, 0);"));
        let bytes = make_db(&setup, 1024);
        let t = read_table(&bytes, "note").unwrap();
        assert_eq!(t.columns, ["Text", "Theme", "Id", "n", "r", "b", "CreatedAt"]);
        assert_eq!(t.rows.len(), 401);
        assert_eq!(t.rows[5][0], Value::Text("note 5".into()));
        assert_eq!(t.rows[5][3], Value::Integer(5 * 1_000_003 - 7));
        assert_eq!(t.rows[0][3], Value::Integer(-7));
        assert_eq!(t.rows[5][4], Value::Real(1.5));
        assert_eq!(t.rows[5][5], Value::Blob(vec![0, 0xff]));
        assert_eq!(t.rows[5][6], Value::Integer(638000000000000000));
        assert_eq!(t.rows[400][0], Value::Text(long));
        assert_eq!(t.rows[400][1], Value::Null);
        assert_eq!(t.rows[400][3], Value::Integer(-1));
    }

    #[test]
    fn integer_primary_key_is_the_row_id() {
        let bytes = make_db("CREATE TABLE Note (id INTEGER PRIMARY KEY, Text TEXT); INSERT INTO Note VALUES (42, 'hi');", 4096);
        let t = read_table(&bytes, "Note").unwrap();
        assert_eq!(t.rows, vec![vec![Value::Integer(42), Value::Text("hi".into())]]);
    }

    #[test]
    fn rejects_other_files() {
        assert!(read_table(b"PK\x03\x04 not a database", "Note").is_err());
        let bytes = make_db("CREATE TABLE Other (a);", 4096);
        assert!(read_table(&bytes, "Note").is_err());
        // A file cut short is an error, not a crash.
        let mut setup = String::from("CREATE TABLE Note (Text TEXT);");
        for i in 0..300 {
            setup.push_str(&format!("INSERT INTO Note VALUES ('{}');", "x".repeat(i)));
        }
        let bytes = make_db(&setup, 1024);
        for cut in [100, 1024, 2048, bytes.len() / 2, bytes.len() - 1] {
            let _ = read_table(&bytes[..cut], "Note");
        }
    }
}
