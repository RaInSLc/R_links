use serde_json::Value;

pub(crate) const JSON_CACHE_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const JSON_ENTRY_BYTES: usize = 2 * 1024 * 1024;

/// 可复核的保守计费模型，不是分配器实测：对象每键额外计入一个节点开销。
pub(crate) fn retained_bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => text.capacity(),
        Value::Array(values) => values
            .capacity()
            .saturating_mul(std::mem::size_of::<Value>())
            .saturating_add(
                values
                    .iter()
                    .map(retained_bytes)
                    .fold(0usize, usize::saturating_add),
            ),
        Value::Object(values) => values.iter().fold(0usize, |total, (key, value)| {
            total
                .saturating_add(key.capacity())
                .saturating_add(
                    std::mem::size_of::<(String, Value)>() + 4 * std::mem::size_of::<usize>(),
                )
                .saturating_add(retained_bytes(value))
        }),
        _ => 0,
    }
}

pub(crate) fn charge(value: &Value) -> usize {
    let bytes = retained_bytes(value);
    if bytes > JSON_ENTRY_BYTES {
        usize::MAX
    } else {
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::search_text_budget::{initialize_value, InitError, TextBudget};

    #[tokio::test]
    async fn json_cancel_releases_reservation_and_can_retry() {
        let budget = TextBudget::new(JSON_CACHE_BYTES);
        assert!(tokio::time::timeout(
            std::time::Duration::from_millis(10),
            initialize_value(
                &budget,
                JSON_ENTRY_BYTES,
                std::future::pending::<Result<Option<Value>, String>>(),
                charge,
            )
        )
        .await
        .is_err());
        assert_eq!(budget.used(), 0);
        assert!(initialize_value(
            &budget,
            JSON_ENTRY_BYTES,
            async { Err::<Option<Value>, _>("失败".into()) },
            charge
        )
        .await
        .is_err());
        assert_eq!(budget.used(), 0);
        let value = serde_json::json!({"nested": ["内容", {"key": "value"}]});
        assert!(retained_bytes(&value) > 0);
        assert!(
            initialize_value(&budget, JSON_ENTRY_BYTES, async { Ok(Some(value)) }, charge)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn parsed_json_is_charged_and_oversized_values_are_not_retained() {
        let value: Value = serde_json::from_str(&format!("[{}0]", "0,".repeat(1023))).unwrap();
        assert!(retained_bytes(&value) > serde_json::to_vec(&value).unwrap().len());
        let budget = TextBudget::new(JSON_CACHE_BYTES);
        let expected = retained_bytes(&value);
        assert!(
            initialize_value(&budget, JSON_ENTRY_BYTES, async { Ok(Some(value)) }, charge)
                .await
                .is_ok()
        );
        assert_eq!(budget.used(), expected);
        let huge = Value::String(String::with_capacity(JSON_ENTRY_BYTES + 1));
        assert!(matches!(
            initialize_value(&budget, JSON_ENTRY_BYTES, async { Ok(Some(huge)) }, charge).await,
            Err(InitError::Uncached(Some(_)))
        ));
        assert_eq!(budget.used(), expected);
        let zero = TextBudget::new(0);
        assert!(matches!(
            initialize_value(
                &zero,
                JSON_ENTRY_BYTES,
                async { panic!("不得下载") },
                charge
            )
            .await,
            Err(InitError::Bypass)
        ));
    }
}
