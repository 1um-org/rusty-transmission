use std::collections::BTreeSet;

use serde_json::Value;
use tr_codec::InfoHash;
use tr_codec::rpc_types::is_torrent_get_field;
use tr_engine::{TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetReq};

use super::{Args, MethodCtx, RpcError, invalid};

pub(super) async fn get(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let result = ctx.engine.torrent_get(request(args)?).await?;
    let mut response = Args::new();
    response.insert("torrents".into(), result.torrents);
    if let Some(removed) = result.removed {
        response.insert("removed".into(), Value::from(removed));
    }
    Ok(Value::Object(response))
}

pub(super) fn request(args: Args) -> Result<TorrentGetReq, RpcError> {
    let mut seen_fields = BTreeSet::new();
    let fields: Vec<_> = args
        .get("fields")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|field| is_torrent_get_field(field))
        .filter(|field| seen_fields.insert(*field))
        .map(str::to_owned)
        .collect();
    if fields.is_empty() {
        return Err(invalid("no fields specified"));
    }
    let format = match args.get("format").and_then(Value::as_str) {
        Some("table") => TorrentGetFormat::Table,
        _ => TorrentGetFormat::Object,
    };
    Ok(TorrentGetReq {
        ids: ids(args.get("ids")),
        fields,
        format,
    })
}

pub(super) fn ids(input: Option<&Value>) -> TorrentGetIds {
    let Some(input) = input else {
        return TorrentGetIds::All;
    };
    if input.as_str() == Some("recently_active") {
        return TorrentGetIds::RecentlyActive;
    }
    let members = input
        .as_array()
        .map_or_else(|| std::slice::from_ref(input), Vec::as_slice);
    let (mut numbers, mut hashes, mut recent) = (BTreeSet::new(), BTreeSet::new(), false);
    let selected = members
        .iter()
        .filter_map(id)
        .filter(|member| match member {
            TorrentGetId::Id(id) => numbers.insert(*id),
            TorrentGetId::Hash(hash) => hashes.insert(*hash),
            _ => !std::mem::replace(&mut recent, true),
        })
        .collect();
    TorrentGetIds::Selected(selected)
}

fn id(value: &Value) -> Option<TorrentGetId> {
    if let Some(text) = value.as_str() {
        return if text == "recently_active" {
            Some(TorrentGetId::RecentlyActive)
        } else {
            InfoHash::from_hex(text).ok().map(TorrentGetId::Hash)
        };
    }
    u32::try_from(value.as_u64()?).ok().map(TorrentGetId::Id)
}
