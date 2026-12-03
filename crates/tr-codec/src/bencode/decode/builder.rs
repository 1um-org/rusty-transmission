use core::ops::Range;
use std::collections::BTreeMap;

use super::{BencEvent, BencVisitor, bencode_err};
use crate::CodecError;
use crate::bencode::BencValue;

enum BuildFrame {
    List(Vec<BencValue>),
    Dict(BTreeMap<Vec<u8>, BencValue>, Option<Vec<u8>>),
}

pub(super) struct ValueBuilder {
    stack: Vec<BuildFrame>,
    pub(super) root: Option<BencValue>,
}

impl ValueBuilder {
    pub(super) fn new() -> Self {
        Self {
            stack: Vec::new(),
            root: None,
        }
    }

    fn push_value(&mut self, val: BencValue) -> Result<(), CodecError> {
        match self.stack.last_mut() {
            Some(BuildFrame::List(items)) => items.push(val),
            Some(BuildFrame::Dict(map, key)) => {
                let k = key.take().ok_or_else(|| bencode_err("missing dict key"))?;
                map.insert(k, val);
            }
            None => self.root = Some(val),
        }
        Ok(())
    }
}

impl BencVisitor for ValueBuilder {
    fn on_event(&mut self, event: BencEvent<'_>, _span: Range<usize>) -> Result<(), CodecError> {
        match event {
            BencEvent::Int(n) => self.push_value(BencValue::Int(n)),
            BencEvent::Bytes(b) => self.push_value(BencValue::Bytes(b.to_vec())),
            BencEvent::StartList => {
                self.stack.push(BuildFrame::List(Vec::new()));
                Ok(())
            }
            BencEvent::EndList => match self.stack.pop() {
                Some(BuildFrame::List(items)) => self.push_value(BencValue::List(items)),
                _ => Err(bencode_err("unexpected end of list")),
            },
            BencEvent::StartDict => {
                self.stack.push(BuildFrame::Dict(BTreeMap::new(), None));
                Ok(())
            }
            BencEvent::DictKey(k) => match self.stack.last_mut() {
                Some(BuildFrame::Dict(_, key)) => {
                    *key = Some(k.to_vec());
                    Ok(())
                }
                _ => Err(bencode_err("unexpected dict key")),
            },
            BencEvent::EndDict => match self.stack.pop() {
                Some(BuildFrame::Dict(map, None)) => self.push_value(BencValue::Dict(map)),
                _ => Err(bencode_err("unexpected end of dict")),
            },
        }
    }
}
