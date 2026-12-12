use serde_json::Value;

pub(super) fn sort_by_requested_ids(response: &mut Value, requested_ids: &[u64]) {
    sort_field(response, "data", requested_ids);
    sort_field(response, "result", requested_ids);
}

fn sort_field(response: &mut Value, field: &str, requested_ids: &[u64]) {
    let Some(items) = response.get_mut(field).and_then(Value::as_array_mut) else {
        return;
    };
    items.sort_by_key(|item| {
        let id = item.get("id").and_then(Value::as_u64);
        requested_ids
            .iter()
            .position(|requested_id| Some(*requested_id) == id)
            .map_or(0, |index| index + 1)
    });
}
