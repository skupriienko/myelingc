#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::json::JsonValue;

pub mod json {
    use std::collections::BTreeMap;

    #[derive(Debug, Clone, PartialEq)]
    pub enum JsonValue {
        Null,
        Bool(bool),
        Int(i64),
        Float(f64),
        Str(String),
        Array(Vec<JsonValue>),
        Object(BTreeMap<String, JsonValue>),
    }

    impl JsonValue {
        pub fn as_str(&self) -> Option<&str> {
            match self {
                JsonValue::Str(s) => Some(s.as_str()),
                _ => None,
            }
        }

        pub fn as_bool(&self) -> Option<bool> {
            match self {
                JsonValue::Bool(b) => Some(*b),
                _ => None,
            }
        }

        pub fn as_f64(&self) -> Option<f64> {
            match self {
                JsonValue::Float(f) => Some(*f),
                JsonValue::Int(i) => Some(*i as f64),
                _ => None,
            }
        }

        pub fn as_i64(&self) -> Option<i64> {
            match self {
                JsonValue::Int(i) => Some(*i),
                JsonValue::Float(f) if f.is_finite() && f.fract() == 0.0 => Some(*f as i64),
                _ => None,
            }
        }

        pub fn as_array(&self) -> Option<&[JsonValue]> {
            match self {
                JsonValue::Array(a) => Some(a.as_slice()),
                _ => None,
            }
        }

        pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
            match self {
                JsonValue::Object(m) => Some(m),
                _ => None,
            }
        }

        pub fn to_json_string(&self) -> String {
            let mut out = String::new();
            self.write_json(&mut out);
            out
        }

        fn write_json(&self, out: &mut String) {
            match self {
                JsonValue::Null => out.push_str("null"),
                JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
                JsonValue::Int(i) => out.push_str(&format!("{i}")),
                JsonValue::Float(n) => {
                    if !n.is_finite() {
                        out.push_str("null");
                    } else if *n == 0.0 {
                        out.push_str("0.0");
                    } else {
                        let s = format!("{n}");
                        out.push_str(&s);
                        if !s.contains('.') && !s.contains('e') && !s.contains('E') {
                            out.push_str(".0");
                        }
                    }
                }
                JsonValue::Str(s) => write_escaped_str(s, out),
                JsonValue::Array(arr) => {
                    out.push('[');
                    for (i, item) in arr.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        item.write_json(out);
                    }
                    out.push(']');
                }
                JsonValue::Object(map) => {
                    out.push('{');
                    for (i, (k, v)) in map.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        write_escaped_str(k, out);
                        out.push(':');
                        v.write_json(out);
                    }
                    out.push('}');
                }
            }
        }
    }

    fn write_escaped_str(s: &str, out: &mut String) {
        out.push('"');
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => out.push(c),
            }
        }
        out.push('"');
    }

    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn new(src: &'a str) -> Self {
            Self {
                bytes: src.as_bytes(),
                pos: 0,
            }
        }

        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }

        fn peek(&mut self) -> Option<u8> {
            self.skip_ws();
            self.bytes.get(self.pos).copied()
        }

        fn parse_value(&mut self) -> Result<JsonValue, String> {
            match self.peek() {
                Some(b'n') => self.parse_null(),
                Some(b't') | Some(b'f') => self.parse_bool(),
                Some(b'"') => self.parse_string().map(JsonValue::Str),
                Some(b'[') => self.parse_array(),
                Some(b'{') => self.parse_object(),
                Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
                Some(ch) => Err(format!("Unexpected byte '{}' at {}", ch as char, self.pos)),
                None => Err("Unexpected end of JSON input".to_string()),
            }
        }

        fn parse_null(&mut self) -> Result<JsonValue, String> {
            if self.bytes[self.pos..].starts_with(b"null") {
                self.pos += 4;
                Ok(JsonValue::Null)
            } else {
                Err("Invalid null literal".to_string())
            }
        }

        fn parse_bool(&mut self) -> Result<JsonValue, String> {
            if self.bytes[self.pos..].starts_with(b"true") {
                self.pos += 4;
                Ok(JsonValue::Bool(true))
            } else if self.bytes[self.pos..].starts_with(b"false") {
                self.pos += 5;
                Ok(JsonValue::Bool(false))
            } else {
                Err("Invalid boolean literal".to_string())
            }
        }

        fn parse_string(&mut self) -> Result<String, String> {
            if self.bytes.get(self.pos) != Some(&b'"') {
                return Err("Expected '\"'".to_string());
            }
            self.pos += 1;
            let mut out = String::new();
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                if b == b'"' {
                    self.pos += 1;
                    return Ok(out);
                }
                if b == b'\\' {
                    self.pos += 1;
                    let esc = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| "Unterminated escape".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err("Invalid \\u escape".to_string());
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|_| "Invalid UTF-8 in \\u escape".to_string())?;
                            let code = u32::from_str_radix(hex, 16)
                                .map_err(|_| "Invalid hex in \\u escape".to_string())?;
                            self.pos += 4;
                            if (0xD800..=0xDBFF).contains(&code) {
                                if self.pos + 6 <= self.bytes.len()
                                    && &self.bytes[self.pos..self.pos + 2] == b"\\u"
                                {
                                    let low_hex = std::str::from_utf8(
                                        &self.bytes[self.pos + 2..self.pos + 6],
                                    )
                                    .map_err(|_| "Invalid UTF-8 in surrogate".to_string())?;
                                    let low = u32::from_str_radix(low_hex, 16)
                                        .map_err(|_| "Invalid hex in surrogate".to_string())?;
                                    if (0xDC00..=0xDFFF).contains(&low) {
                                        self.pos += 6;
                                        let combined =
                                            0x10000 + (((code - 0xD800) << 10) | (low - 0xDC00));
                                        let ch = char::from_u32(combined)
                                            .ok_or_else(|| "Invalid surrogate pair".to_string())?;
                                        out.push(ch);
                                        continue;
                                    }
                                }
                                return Err("Unpaired high surrogate".to_string());
                            }
                            let ch = char::from_u32(code)
                                .ok_or_else(|| "Invalid codepoint".to_string())?;
                            out.push(ch);
                        }
                        other => return Err(format!("Invalid escape \\{}", other as char)),
                    }
                } else {
                    let rest = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "Invalid UTF-8 in string".to_string())?;
                    let ch = rest.chars().next().ok_or_else(|| "EOF".to_string())?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
            Err("Unterminated string".to_string())
        }

        fn parse_number(&mut self) -> Result<JsonValue, String> {
            let start = self.pos;
            if self.bytes.get(self.pos) == Some(&b'-') {
                self.pos += 1;
            }
            let mut is_float = false;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
            if self.bytes.get(self.pos) == Some(&b'.') {
                is_float = true;
                self.pos += 1;
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
            }
            if matches!(self.bytes.get(self.pos), Some(b'e') | Some(b'E')) {
                is_float = true;
                self.pos += 1;
                if matches!(self.bytes.get(self.pos), Some(b'+') | Some(b'-')) {
                    self.pos += 1;
                }
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                    self.pos += 1;
                }
            }
            let s = std::str::from_utf8(&self.bytes[start..self.pos])
                .map_err(|_| "Invalid UTF-8 in number".to_string())?;
            if is_float {
                let f: f64 = s.parse().map_err(|_| format!("Invalid float: {s}"))?;
                Ok(JsonValue::Float(f))
            } else if let Ok(i) = s.parse::<i64>() {
                Ok(JsonValue::Int(i))
            } else {
                let f: f64 = s.parse().map_err(|_| format!("Invalid number: {s}"))?;
                Ok(JsonValue::Float(f))
            }
        }

        fn parse_array(&mut self) -> Result<JsonValue, String> {
            self.pos += 1;
            let mut items = Vec::new();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(JsonValue::Array(items));
            }
            loop {
                items.push(self.parse_value()?);
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        return Ok(JsonValue::Array(items));
                    }
                    _ => return Err("Expected ',' or ']' in array".to_string()),
                }
            }
        }

        fn parse_object(&mut self) -> Result<JsonValue, String> {
            self.pos += 1;
            let mut map = BTreeMap::new();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(JsonValue::Object(map));
            }
            loop {
                if self.peek() != Some(b'"') {
                    return Err("Expected string key in object".to_string());
                }
                let key = self.parse_string()?;
                if self.peek() != Some(b':') {
                    return Err("Expected ':' after object key".to_string());
                }
                self.pos += 1;
                let val = self.parse_value()?;
                map.insert(key, val);
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        return Ok(JsonValue::Object(map));
                    }
                    _ => return Err("Expected ',' or '}' in object".to_string()),
                }
            }
        }
    }

    pub fn parse_json(src: &str) -> Result<JsonValue, String> {
        let mut p = Parser::new(src);
        let val = p.parse_value()?;
        p.skip_ws();
        if p.pos != p.bytes.len() {
            return Err("Trailing characters after JSON value".to_string());
        }
        Ok(val)
    }
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

fn obj(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert(k.to_string(), v);
    }
    JsonValue::Object(m)
}

pub fn ok_response(result: JsonValue) -> JsonValue {
    obj(vec![("ok", JsonValue::Bool(true)), ("result", result)])
}

pub fn err_response(msg: &str) -> JsonValue {
    obj(vec![
        ("ok", JsonValue::Bool(false)),
        ("error", JsonValue::Str(msg.to_string())),
    ])
}

fn normalize_note_id(raw: &str) -> String {
    let mut s = raw.trim().to_lowercase();
    if let Some(idx) = s.find('|') {
        s.truncate(idx);
    }
    if let Some(idx) = s.find('#') {
        s.truncate(idx);
    }
    let s = s.trim();
    let s = s.strip_suffix(".md").unwrap_or(s);
    if let Some(last) = s.rsplit('/').next() {
        last.trim().to_string()
    } else {
        s.trim().to_string()
    }
}

fn extract_links_from_text(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    // Extract [[wikilinks]]
    let mut rest = content;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        if let Some(end) = after.find("]]") {
            let target = normalize_note_id(&after[..end]);
            if !target.is_empty() {
                out.push(target);
            }
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
    // Extract Markdown links [label](target)
    let mut md_rest = content;
    while let Some(open_p) = md_rest.find("](") {
        let after = &md_rest[open_p + 2..];
        if let Some(close_p) = after.find(')') {
            let raw_target = after[..close_p].trim();
            if !raw_target.starts_with("http://") && !raw_target.starts_with("https://") {
                let target = normalize_note_id(raw_target);
                if !target.is_empty() {
                    out.push(target);
                }
            }
            md_rest = &after[close_p + 1..];
        } else {
            break;
        }
    }
    out
}

pub fn mark_and_sweep_notes(payload: &BTreeMap<String, JsonValue>) -> JsonValue {
    let notes_arr = payload
        .get("notes")
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);
    let explicit_roots: BTreeSet<String> = payload
        .get("roots")
        .and_then(JsonValue::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(JsonValue::as_str)
                .map(normalize_note_id)
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let mut all_ids: BTreeSet<String> = BTreeSet::new();
    let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut auto_roots: BTreeSet<String> = BTreeSet::new();

    for item in notes_arr {
        let Some(m) = item.as_object() else {
            continue;
        };
        let raw_id = m.get("id").and_then(JsonValue::as_str).unwrap_or("");
        let nid = normalize_note_id(raw_id);
        if nid.is_empty() {
            continue;
        }
        all_ids.insert(nid.clone());
        let entry = adj.entry(nid.clone()).or_default();

        if m.get("is_root").and_then(JsonValue::as_bool) == Some(true) {
            auto_roots.insert(nid.clone());
        }
        if let Some(tags) = m.get("tags").and_then(JsonValue::as_array) {
            for t in tags {
                if let Some(ts) = t.as_str() {
                    let tl = ts.trim().to_lowercase();
                    if tl == "goal" || tl == "#goal" || tl == "root" || tl == "#root" {
                        auto_roots.insert(nid.clone());
                    }
                }
            }
        }
        if let Some(links) = m.get("links").and_then(JsonValue::as_array) {
            for l in links {
                if let Some(ls) = l.as_str() {
                    let norm = normalize_note_id(ls);
                    if !norm.is_empty() {
                        entry.insert(norm);
                    }
                }
            }
        }
        if let Some(content) = m.get("content").and_then(JsonValue::as_str) {
            for target in extract_links_from_text(content) {
                entry.insert(target);
            }
        }
    }

    let roots: BTreeSet<String> = if explicit_roots.is_empty() {
        auto_roots
    } else {
        explicit_roots
    };

    let mut reachable: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    for r in &roots {
        if all_ids.contains(r) && reachable.insert(r.clone()) {
            queue.push_back(r.clone());
        }
    }

    while let Some(cur) = queue.pop_front() {
        if let Some(neighbors) = adj.get(&cur) {
            for nxt in neighbors {
                if all_ids.contains(nxt) && reachable.insert(nxt.clone()) {
                    queue.push_back(nxt.clone());
                }
            }
        }
    }

    let unreachable: Vec<JsonValue> = all_ids
        .difference(&reachable)
        .map(|s| JsonValue::Str(s.clone()))
        .collect();
    let reachable_vec: Vec<JsonValue> = reachable
        .iter()
        .map(|s| JsonValue::Str(s.clone()))
        .collect();

    let total = all_ids.len();
    let gc_ratio = if total == 0 {
        0.0
    } else {
        unreachable.len() as f64 / total as f64
    };

    obj(vec![
        ("root_count", JsonValue::Int(roots.len() as i64)),
        ("total_notes", JsonValue::Int(total as i64)),
        ("reachable_count", JsonValue::Int(reachable_vec.len() as i64)),
        ("unreachable_count", JsonValue::Int(unreachable.len() as i64)),
        ("gc_ratio", JsonValue::Float(round4(gc_ratio))),
        ("reachable_ids", JsonValue::Array(reachable_vec)),
        ("unreachable_ids", JsonValue::Array(unreachable)),
        ("backend", JsonValue::Str("rust".to_string())),
    ])
}

pub fn score_ebbinghaus_decay(payload: &BTreeMap<String, JsonValue>) -> JsonValue {
    let records = payload
        .get("records")
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);
    let now_ts = payload.get("now_ts").and_then(JsonValue::as_f64);

    let mut scores: Vec<JsonValue> = Vec::new();
    let mut sum_retention: f64 = 0.0;
    let mut at_risk_count: i64 = 0;

    for item in records {
        let Some(m) = item.as_object() else {
            continue;
        };
        let id = m.get("id").and_then(JsonValue::as_str).unwrap_or("unnamed");
        let elapsed_days = if let Some(ed) = m.get("elapsed_days").and_then(JsonValue::as_f64) {
            ed.max(0.0)
        } else if let (Some(now), Some(mtime)) = (now_ts, m.get("mtime_ts").and_then(JsonValue::as_f64)) {
            ((now - mtime) / 86400.0).max(0.0)
        } else {
            0.0
        };
        let review_count = m
            .get("review_count")
            .and_then(JsonValue::as_f64)
            .unwrap_or(0.0)
            .max(0.0);
        let link_degree = m
            .get("link_degree")
            .and_then(JsonValue::as_f64)
            .unwrap_or(0.0)
            .max(0.0);
        let base_s = m
            .get("base_stability_days")
            .and_then(JsonValue::as_f64)
            .unwrap_or(2.0)
            .max(0.5);

        let stability = (base_s * (1.0 + 0.6 * review_count + 0.25 * link_degree)).max(0.5);
        let retention = (-elapsed_days / stability).exp().clamp(0.0, 1.0);
        let needs_review = retention < 0.5;
        if needs_review {
            at_risk_count += 1;
        }
        sum_retention += retention;

        scores.push(obj(vec![
            ("id", JsonValue::Str(id.to_string())),
            ("elapsed_days", JsonValue::Float(round4(elapsed_days))),
            ("stability_days", JsonValue::Float(round4(stability))),
            ("retention", JsonValue::Float(round4(retention))),
            ("needs_review", JsonValue::Bool(needs_review)),
        ]));
    }

    let count = scores.len();
    let mean_retention = if count == 0 {
        1.0
    } else {
        sum_retention / count as f64
    };

    obj(vec![
        ("note_count", JsonValue::Int(count as i64)),
        ("at_risk_count", JsonValue::Int(at_risk_count)),
        ("mean_retention", JsonValue::Float(round4(mean_retention))),
        ("scores", JsonValue::Array(scores)),
        ("backend", JsonValue::Str("rust".to_string())),
    ])
}

pub fn update_myelin_weights(payload: &BTreeMap<String, JsonValue>) -> JsonValue {
    let edges_arr = payload
        .get("edges")
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);
    let traversals_arr = payload
        .get("traversals")
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);

    let reinforce_delta = payload
        .get("reinforce_delta")
        .and_then(JsonValue::as_f64)
        .unwrap_or(0.25)
        .max(0.0);
    let decay_rate = payload
        .get("decay_rate")
        .and_then(JsonValue::as_f64)
        .unwrap_or(0.10)
        .clamp(0.0, 1.0);
    let prune_threshold = payload
        .get("prune_threshold")
        .and_then(JsonValue::as_f64)
        .unwrap_or(0.15)
        .clamp(0.0, 1.0);

    let mut edge_map: BTreeMap<(String, String), f64> = BTreeMap::new();
    for item in edges_arr {
        let Some(m) = item.as_object() else {
            continue;
        };
        let src = normalize_note_id(m.get("src").and_then(JsonValue::as_str).unwrap_or(""));
        let dst = normalize_note_id(m.get("dst").and_then(JsonValue::as_str).unwrap_or(""));
        if src.is_empty() || dst.is_empty() {
            continue;
        }
        let w = m
            .get("weight")
            .and_then(JsonValue::as_f64)
            .unwrap_or(0.5)
            .clamp(0.0, 1.0);
        edge_map.insert((src, dst), w);
    }

    let mut traversed: BTreeSet<(String, String)> = BTreeSet::new();
    for item in traversals_arr {
        if let Some(m) = item.as_object() {
            let src = normalize_note_id(m.get("src").and_then(JsonValue::as_str).unwrap_or(""));
            let dst = normalize_note_id(m.get("dst").and_then(JsonValue::as_str).unwrap_or(""));
            if !src.is_empty() && !dst.is_empty() {
                traversed.insert((src, dst));
            }
        } else if let Some(arr) = item.as_array() {
            if arr.len() >= 2 {
                let src = normalize_note_id(arr[0].as_str().unwrap_or(""));
                let dst = normalize_note_id(arr[1].as_str().unwrap_or(""));
                if !src.is_empty() && !dst.is_empty() {
                    traversed.insert((src, dst));
                }
            }
        }
    }

    let total_edges_in = edge_map.len();
    let mut active_edges: Vec<JsonValue> = Vec::new();
    let mut pruned_edges: Vec<JsonValue> = Vec::new();
    let mut sum_active_weight: f64 = 0.0;

    for ((src, dst), old_w) in edge_map {
        let new_w = if traversed.contains(&(src.clone(), dst.clone())) {
            (old_w + reinforce_delta).clamp(0.0, 1.0)
        } else {
            (old_w * (1.0 - decay_rate)).clamp(0.0, 1.0)
        };
        let entry = obj(vec![
            ("src", JsonValue::Str(src)),
            ("dst", JsonValue::Str(dst)),
            ("weight", JsonValue::Float(round4(new_w))),
        ]);
        if new_w < prune_threshold {
            pruned_edges.push(entry);
        } else {
            sum_active_weight += new_w;
            active_edges.push(entry);
        }
    }

    let mean_weight = if active_edges.is_empty() {
        0.0
    } else {
        sum_active_weight / active_edges.len() as f64
    };

    obj(vec![
        ("total_edges_in", JsonValue::Int(total_edges_in as i64)),
        ("active_count", JsonValue::Int(active_edges.len() as i64)),
        ("pruned_count", JsonValue::Int(pruned_edges.len() as i64)),
        ("mean_weight", JsonValue::Float(round4(mean_weight))),
        ("active_edges", JsonValue::Array(active_edges)),
        ("pruned_edges", JsonValue::Array(pruned_edges)),
        ("backend", JsonValue::Str("rust".to_string())),
    ])
}

pub fn check_active_recall_gate(payload: &BTreeMap<String, JsonValue>) -> JsonValue {
    let prompts = payload
        .get("prior_prompts")
        .and_then(JsonValue::as_array)
        .unwrap_or(&[]);
    let new_note_count = payload
        .get("new_note_count")
        .and_then(JsonValue::as_i64)
        .unwrap_or(1)
        .max(0);
    let min_pass_rate = payload
        .get("min_pass_rate")
        .and_then(JsonValue::as_f64)
        .unwrap_or(0.70)
        .clamp(0.0, 1.0);

    let mut prompt_count: i64 = 0;
    let mut passed_count: i64 = 0;

    for item in prompts {
        let Some(m) = item.as_object() else {
            continue;
        };
        prompt_count += 1;
        let passed = if let Some(b) = m.get("passed").and_then(JsonValue::as_bool) {
            b
        } else {
            let exp = m
                .get("expected")
                .and_then(JsonValue::as_str)
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let ans = m
                .get("answer")
                .and_then(JsonValue::as_str)
                .unwrap_or("")
                .trim()
                .to_lowercase();
            !exp.is_empty() && exp == ans
        };
        if passed {
            passed_count += 1;
        }
    }

    let pass_rate = if prompt_count == 0 {
        1.0
    } else {
        passed_count as f64 / prompt_count as f64
    };
    let gate_open = pass_rate >= min_pass_rate;
    let allowed_ingest_count = if gate_open { new_note_count } else { 0 };
    let blocked_reason = if gate_open {
        ""
    } else {
        "Active recall pass_rate is below min_pass_rate; complete prior recall prompts before ingesting new notes."
    };

    obj(vec![
        ("prompt_count", JsonValue::Int(prompt_count)),
        ("passed_count", JsonValue::Int(passed_count)),
        ("pass_rate", JsonValue::Float(round4(pass_rate))),
        ("min_pass_rate", JsonValue::Float(round4(min_pass_rate))),
        ("gate_open", JsonValue::Bool(gate_open)),
        ("allowed_ingest_count", JsonValue::Int(allowed_ingest_count)),
        ("blocked_reason", JsonValue::Str(blocked_reason.to_string())),
        ("backend", JsonValue::Str("rust".to_string())),
    ])
}

pub fn dispatch_request(req: &JsonValue) -> JsonValue {
    let Some(map) = req.as_object() else {
        return err_response("Request must be a JSON object");
    };
    let Some(op) = map.get("op").and_then(JsonValue::as_str) else {
        return err_response("Missing string field 'op'");
    };
    let empty_payload = BTreeMap::new();
    let payload = map
        .get("payload")
        .and_then(JsonValue::as_object)
        .unwrap_or(&empty_payload);

    match op {
        "ping" => ok_response(obj(vec![
            ("pong", JsonValue::Bool(true)),
            ("worker", JsonValue::Str("pkm-myelin-worker".to_string())),
            ("forbid_unsafe", JsonValue::Bool(true)),
        ])),
        "mark_and_sweep_notes" => ok_response(mark_and_sweep_notes(payload)),
        "score_ebbinghaus_decay" => ok_response(score_ebbinghaus_decay(payload)),
        "update_myelin_weights" => ok_response(update_myelin_weights(payload)),
        "check_active_recall_gate" => ok_response(check_active_recall_gate(payload)),
        other => err_response(&format!("Unknown op '{other}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;

    #[test]
    fn test_ping() {
        let req = parse_json(r#"{"op":"ping","payload":{}}"#).unwrap();
        let resp = dispatch_request(&req);
        assert_eq!(resp.as_object().unwrap().get("ok"), Some(&JsonValue::Bool(true)));
    }

    #[test]
    fn test_mark_and_sweep_notes() {
        let req = parse_json(
            r#"{"op":"mark_and_sweep_notes","payload":{"roots":["goal-q3"],"notes":[{"id":"goal-q3","content":"See [[arch-plan]] and [spec](spec-doc.md)"},{"id":"arch-plan","content":"Core design"},{"id":"spec-doc","content":"Details"},{"id":"grudge-old","content":"Unreachable stale note"}]}}"#,
        )
        .unwrap();
        let resp = dispatch_request(&req);
        let res = resp.as_object().unwrap().get("result").unwrap().as_object().unwrap();
        assert_eq!(res.get("reachable_count"), Some(&JsonValue::Int(3)));
        assert_eq!(res.get("unreachable_count"), Some(&JsonValue::Int(1)));
    }

    #[test]
    fn test_ebbinghaus_and_myelin() {
        let ebb = parse_json(
            r#"{"op":"score_ebbinghaus_decay","payload":{"records":[{"id":"fresh","elapsed_days":0.5,"review_count":3,"link_degree":2},{"id":"stale","elapsed_days":30.0,"review_count":0,"link_degree":0}]}}"#,
        )
        .unwrap();
        let ebb_res = dispatch_request(&ebb).as_object().unwrap().get("result").unwrap().as_object().unwrap().clone();
        assert_eq!(ebb_res.get("at_risk_count"), Some(&JsonValue::Int(1)));

        let mye = parse_json(
            r#"{"op":"update_myelin_weights","payload":{"edges":[{"src":"a","dst":"b","weight":0.5},{"src":"c","dst":"d","weight":0.16}],"traversals":[["a","b"]],"reinforce_delta":0.25,"decay_rate":0.10,"prune_threshold":0.15}}"#,
        )
        .unwrap();
        let mye_res = dispatch_request(&mye).as_object().unwrap().get("result").unwrap().as_object().unwrap().clone();
        assert_eq!(mye_res.get("active_count"), Some(&JsonValue::Int(1)));
        assert_eq!(mye_res.get("pruned_count"), Some(&JsonValue::Int(1)));
    }

    #[test]
    fn test_active_recall_gate() {
        let open_req = parse_json(
            r#"{"op":"check_active_recall_gate","payload":{"prior_prompts":[{"passed":true},{"expected":"TCP","answer":"tcp"}],"new_note_count":3}}"#,
        )
        .unwrap();
        let open_res = dispatch_request(&open_req).as_object().unwrap().get("result").unwrap().as_object().unwrap().clone();
        assert_eq!(open_res.get("gate_open"), Some(&JsonValue::Bool(true)));
        assert_eq!(open_res.get("allowed_ingest_count"), Some(&JsonValue::Int(3)));

        let closed_req = parse_json(
            r#"{"op":"check_active_recall_gate","payload":{"prior_prompts":[{"passed":false},{"passed":false},{"passed":true}],"new_note_count":3}}"#,
        )
        .unwrap();
        let closed_res = dispatch_request(&closed_req).as_object().unwrap().get("result").unwrap().as_object().unwrap().clone();
        assert_eq!(closed_res.get("gate_open"), Some(&JsonValue::Bool(false)));
        assert_eq!(closed_res.get("allowed_ingest_count"), Some(&JsonValue::Int(0)));
    }
}
