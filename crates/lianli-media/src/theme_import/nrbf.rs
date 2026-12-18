//! Parses .NET binary records as plain data, never loading or constructing types.

use anyhow::{bail, ensure, Context, Result};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::path::Path;

const MAX_FILE: u64 = 24 * 1024 * 1024;
const MAX_DEPTH: usize = 32;
const MAX_NODES: usize = 32_768;
const MAX_STRING: usize = 4096;

type Document = (Value, Vec<Vec<u8>>);

/// Bitmaps are separate so each reference costs one index, not a copy of the image.
pub(super) fn read(path: &Path) -> Result<Document> {
    parse(&lianli_shared::theme3d::read_regular(path, MAX_FILE)?)
}

#[derive(Clone)]
struct Schema<'a> {
    class: &'a str,
    fields: Vec<(&'a str, Option<u8>)>,
}

enum Node<'a> {
    Scalar(Value),
    Ref(i32),
    Bytes(usize),
    Text(&'a str),
    Array(Vec<Node<'a>>),
    Object(&'a str, Vec<(&'a str, Node<'a>)>),
}

#[derive(Default)]
struct Reader<'a> {
    input: &'a [u8],
    objects: HashMap<i32, Node<'a>>,
    schemas: HashMap<i32, Schema<'a>>,
    blobs: Vec<Vec<u8>>,
    nodes: usize,
}

fn parse(input: &[u8]) -> Result<Document> {
    let mut r = Reader {
        input,
        ..Default::default()
    };
    ensure!(r.byte()? == 0, "Missing NRBF header");
    let root = r.int()?;
    ensure!(
        root > 0 && r.int()? == -1 && r.int()? == 1 && r.int()? == 0,
        "Invalid NRBF header"
    );
    // Some files retain bytes from a previous, larger serialization after MessageEnd.
    while r.input.first() != Some(&11) {
        r.record(0)?;
    }
    let mut budget = Budget {
        nodes: MAX_NODES,
        text: 4 * 1024 * 1024,
    };
    let value = r.expand(&Node::Ref(root), 0, &mut budget)?;
    Ok((value, r.blobs))
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, tail) = self
            .input
            .split_at_checked(n)
            .context("Truncated NRBF record")?;
        self.input = tail;
        Ok(head)
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn int(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into()?))
    }

    fn count(&mut self, limit: usize) -> Result<usize> {
        let n = usize::try_from(self.int()?)?;
        ensure!(n <= limit, "NRBF count exceeds limit");
        Ok(n)
    }

    fn string(&mut self) -> Result<&'a str> {
        // The 4096-byte limit fits two 7-bit length bytes.
        let first = self.byte()?;
        let mut len = usize::from(first);
        if first >= 128 {
            let high = self.byte()?;
            ensure!((1..128).contains(&high), "Invalid NRBF length");
            len = (len & 127) | (usize::from(high) << 7);
        }
        ensure!(len <= MAX_STRING, "NRBF string too long");
        Ok(std::str::from_utf8(self.take(len)?)?)
    }

    fn primitive(&mut self, kind: u8) -> Result<Value> {
        let value = match kind {
            1 => match self.byte()? {
                0 => Value::Bool(false),
                1 => Value::Bool(true),
                _ => bail!("Invalid NRBF boolean"),
            },
            2 => self.byte()?.into(),
            6 => f64::from_le_bytes(self.take(8)?.try_into()?).into(),
            7 => i16::from_le_bytes(self.take(2)?.try_into()?).into(),
            8 => self.int()?.into(),
            9 => i64::from_le_bytes(self.take(8)?.try_into()?).into(),
            11 => f32::from_le_bytes(self.take(4)?.try_into()?).into(),
            _ => bail!("Unsupported NRBF primitive {kind}"),
        };
        ensure!(!value.is_null(), "Non-finite NRBF number");
        Ok(value)
    }

    fn member_type(&mut self, kind: u8) -> Result<Option<u8>> {
        match kind {
            0 => return Ok(Some(self.byte()?)),
            1 | 2 | 5 | 6 => {}
            3 => {
                self.string()?;
            }
            4 => {
                self.string()?;
                self.int()?;
            }
            7 => ensure!(self.byte()? == 2, "Expected a byte array"),
            _ => bail!("Unsupported NRBF member type {kind}"),
        }
        Ok(None)
    }

    fn schema(&mut self, library: bool) -> Result<Schema<'a>> {
        let class = self.string()?;
        let n = self.count(128)?;
        let mut fields = Vec::with_capacity(n);
        for _ in 0..n {
            fields.push((self.string()?, None));
        }
        let types = self.take(n)?;
        for ((_, primitive), kind) in fields.iter_mut().zip(types) {
            *primitive = self.member_type(*kind)?;
        }
        if library {
            self.int()?;
        }
        Ok(Schema { class, fields })
    }

    fn array(&mut self, depth: usize, n: usize) -> Result<Node<'a>> {
        let mut elements = Vec::new();
        while elements.len() < n {
            if matches!(self.input.first(), Some(13 | 14)) {
                let count = if self.byte()? == 13 {
                    self.byte()? as usize
                } else {
                    self.count(n)?
                };
                ensure!(
                    count > 0 && count <= n - elements.len(),
                    "Invalid NRBF null run"
                );
                self.charge(count)?;
                elements.resize_with(elements.len() + count, || Node::Scalar(Value::Null));
            } else {
                elements.push(self.record(depth + 1)?);
            }
        }
        Ok(Node::Array(elements))
    }

    fn charge(&mut self, count: usize) -> Result<()> {
        self.nodes += count;
        ensure!(self.nodes <= MAX_NODES, "Too many NRBF records");
        Ok(())
    }

    fn record(&mut self, depth: usize) -> Result<Node<'a>> {
        ensure!(depth <= MAX_DEPTH, "NRBF records nested too deeply");
        let tag = loop {
            self.charge(1)?;
            let tag = self.byte()?;
            if tag != 12 {
                break tag;
            }
            self.int()?;
            self.string()?;
        };
        match tag {
            9 => return Ok(Node::Ref(self.int()?)),
            10 => return Ok(Node::Scalar(Value::Null)),
            _ => {}
        }
        let id = self.int()?;
        ensure!(
            id != 0 && !self.objects.contains_key(&id),
            "Invalid NRBF object id"
        );
        let node = match tag {
            1 | 4 | 5 => {
                let schema = if tag == 1 {
                    let key = self.int()?;
                    self.schemas
                        .get(&key)
                        .context("Missing NRBF class")?
                        .clone()
                } else {
                    let schema = self.schema(tag == 5)?;
                    self.schemas.insert(id, schema.clone());
                    schema
                };
                self.charge(schema.fields.len())?;
                let mut fields = Vec::with_capacity(schema.fields.len());
                for (name, primitive) in schema.fields {
                    let value = match primitive {
                        Some(kind) => Node::Scalar(self.primitive(kind)?),
                        None => self.record(depth + 1)?,
                    };
                    fields.push((name, value));
                }
                Node::Object(schema.class, fields)
            }
            6 => Node::Text(self.string()?),
            7 => {
                ensure!(
                    self.byte()? <= 1 && self.int()? == 1,
                    "Unsupported NRBF array shape"
                );
                let n = self.count(MAX_NODES)?;
                let kind = self.byte()?;
                ensure!(
                    self.member_type(kind)?.is_none(),
                    "Unexpected primitive array"
                );
                self.array(depth, n)?
            }
            15 => {
                let len = self.count(MAX_FILE as usize)?;
                ensure!(self.byte()? == 2, "Expected a byte array");
                let bytes = self.take(len)?;
                let index = self.blobs.len();
                self.blobs.push(bytes.to_vec());
                Node::Bytes(index)
            }
            16 | 17 => {
                let n = self.count(MAX_NODES)?;
                self.array(depth, n)?
            }
            _ => bail!("Unsupported NRBF record {tag}"),
        };
        ensure!(
            self.objects.insert(id, node).is_none(),
            "Duplicate NRBF object id"
        );
        Ok(Node::Ref(id))
    }

    fn expand(&self, node: &Node<'a>, depth: usize, budget: &mut Budget) -> Result<Value> {
        ensure!(depth <= MAX_DEPTH, "Cyclic or deeply nested NRBF reference");
        budget.nodes = budget
            .nodes
            .checked_sub(1)
            .context("Excessive NRBF expansion")?;
        let node = match node {
            Node::Ref(id) => self.objects.get(id).context("Unknown NRBF reference")?,
            _ => node,
        };
        match node {
            Node::Scalar(v) => Ok(v.clone()),
            Node::Text(text) => Ok(budget.string(text)?.into()),
            Node::Array(items) => items
                .iter()
                .map(|item| self.expand(item, depth + 1, budget))
                .collect::<Result<Vec<_>>>()
                .map(Value::Array),
            Node::Object(class, fields) => {
                if class.starts_with("System.Drawing.Bitmap") {
                    let Some((_, Node::Ref(id))) = fields.iter().find(|(name, _)| *name == "Data")
                    else {
                        bail!("Missing bitmap data");
                    };
                    let Some(Node::Bytes(index)) = self.objects.get(id) else {
                        bail!("Invalid bitmap data");
                    };
                    return Ok(serde_json::json!({ "$bitmap": index }));
                }
                let mut map = Map::new();
                for (name, value) in fields {
                    let name = name.rsplit('<').next().unwrap_or_default();
                    let name = name.strip_suffix(">k__BackingField").unwrap_or(name);
                    ensure!(!name.starts_with('$'), "Reserved NRBF field");
                    // Derived members come first, so a base field hidden by `new` must not replace them.
                    if map.contains_key(name) {
                        continue;
                    }
                    map.insert(budget.string(name)?, self.expand(value, depth + 1, budget)?);
                }
                simplify(class, map)
            }
            _ => bail!("Unexpected NRBF byte array or reference"),
        }
    }
}

// Small records can reference one collection or string many times, so bound the expansion.
struct Budget {
    nodes: usize,
    text: usize,
}

impl Budget {
    fn string(&mut self, text: &str) -> Result<String> {
        self.text = self
            .text
            .checked_sub(text.len())
            .context("Excessive NRBF text")?;
        Ok(text.to_owned())
    }
}

fn simplify(class: &str, mut fields: Map<String, Value>) -> Result<Value> {
    if class.starts_with("System.Collections.Generic.List") {
        let Some(Value::Array(mut items)) = fields.remove("_items") else {
            bail!("Invalid NRBF list");
        };
        let size = fields
            .get("_size")
            .and_then(Value::as_u64)
            .context("Invalid NRBF list size")?;
        ensure!(size <= items.len() as u64, "Invalid NRBF list size");
        items.truncate(size as usize);
        return Ok(Value::Array(items));
    }
    if class.starts_with("System.Collections.Generic.Dictionary") {
        let Some(Value::Array(pairs)) = fields.remove("KeyValuePairs") else {
            bail!("Invalid NRBF dictionary");
        };
        let mut dict = Map::new();
        for pair in pairs {
            let Value::Object(mut pair) = pair else {
                bail!("Invalid NRBF pair")
            };
            let Some(Value::String(key)) = pair.remove("key") else {
                bail!("Invalid NRBF dictionary key");
            };
            let value = pair
                .remove("value")
                .context("Missing NRBF dictionary value")?;
            ensure!(
                dict.insert(key, value).is_none(),
                "Duplicate NRBF dictionary key"
            );
        }
        return Ok(Value::Object(dict));
    }
    if class == "System.Drawing.Color" {
        // Named colors store a zero placeholder; reject only where a bar uses one.
        const ARGB_VALID: u64 = 2;
        if fields
            .get("state")
            .is_some_and(|state| state.as_u64() != Some(ARGB_VALID))
        {
            return Ok(serde_json::json!({ "$unsupportedColor": true }));
        }
        let argb = fields
            .get("value")
            .and_then(Value::as_i64)
            .context("Invalid NRBF color")? as u32;
        return Ok(serde_json::json!({ "argb": argb }));
    }
    Ok(Value::Object(fields))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(records: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0];
        for field in [1_i32, -1, 1, 0] {
            bytes.extend(field.to_le_bytes());
        }
        bytes.extend(records);
        bytes.push(11);
        bytes
    }

    #[test]
    fn resolves_forward_bitmap_reference_and_stops_at_message_end() {
        let mut records = vec![4, 1, 0, 0, 0];
        let class = b"System.Drawing.Bitmap";
        records.push(class.len() as u8);
        records.extend(class);
        records.extend([1, 0, 0, 0, 4]);
        records.extend(b"Data");
        records.extend([7, 2, 9, 2, 0, 0, 0]);
        records.extend([15, 2, 0, 0, 0, 3, 0, 0, 0, 2, 7, 8, 9]);
        let mut bytes = message(&records);
        assert!(parse(&bytes[..bytes.len() - 1]).is_err());
        bytes.extend([255, 1, 2]);
        let (value, blobs) = parse(&bytes).unwrap();
        assert_eq!(value["$bitmap"], 0);
        assert_eq!(blobs, [vec![7, 8, 9]]);
    }

    #[test]
    fn named_colors_remain_distinct_from_explicit_black() {
        let mut fields = Map::new();
        fields.insert("state".into(), 1.into());
        fields.insert("knownColor".into(), 141.into());
        fields.insert("value".into(), 0.into());
        let named = simplify("System.Drawing.Color", fields.clone()).unwrap();
        assert_eq!(named["$unsupportedColor"], true);
        assert!(named.get("argb").is_none());
        fields.insert("state".into(), 2.into());
        fields.insert("knownColor".into(), 0.into());
        fields.insert("value".into(), 0xff000000u32.into());
        let black = simplify("System.Drawing.Color", fields).unwrap();
        assert_eq!(black["argb"], 0xff000000u32);
    }

    #[test]
    fn unpacks_lists_dictionaries_and_signed_colors() {
        let mut color = Map::new();
        color.insert("value".into(), (-1).into());
        let value = simplify("System.Drawing.Color", color).unwrap();
        assert_eq!(value["argb"], u32::MAX);
        let mut list = Map::new();
        list.insert("_items".into(), Value::Array(vec![value, Value::Null]));
        list.insert("_size".into(), 1.into());
        let values = simplify("System.Collections.Generic.List", list).unwrap();
        let mut dict = Map::new();
        dict.insert(
            "KeyValuePairs".into(),
            serde_json::json!([{"key":"sample","value":values}]),
        );
        let value = simplify("System.Collections.Generic.Dictionary", dict).unwrap();
        assert_eq!(value, serde_json::json!({"sample":[{"argb":u32::MAX}]}));
    }

    #[test]
    fn rejects_malformed_lengths_references_and_array_runs() {
        for records in [
            &[6, 1, 0, 0, 0, 128, 128][..],
            &[15, 1, 0, 0, 0, 255, 255, 255, 255, 2],
            &[15, 1, 0, 0, 0, 255, 255, 255, 127, 2],
            &[16, 1, 0, 0, 0, 1, 0, 0, 0, 13, 2],
            &[16, 1, 0, 0, 0, 1, 0, 0, 0, 13, 0],
            &[16, 1, 0, 0, 0, 1, 0, 0, 0, 9, 2, 0, 0, 0],
            &[16, 1, 0, 0, 0, 1, 0, 0, 0, 9, 1, 0, 0, 0],
        ] {
            assert!(parse(&message(records)).is_err());
        }
    }

    #[test]
    fn rejects_exponential_reference_expansion() {
        let mut records = Vec::new();
        for id in 1..=16 {
            records.extend([16, id, 0, 0, 0, 2, 0, 0, 0]);
            for _ in 0..2 {
                records.extend([9, id + 1, 0, 0, 0]);
            }
        }
        records.extend([6, 17, 0, 0, 0, 1, b'x']);
        assert!(parse(&message(&records))
            .unwrap_err()
            .to_string()
            .contains("expansion"));
    }
}
