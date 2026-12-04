use super::*;

/// 错误展示文字与恢复策略分离；此枚举只在请求/解析边界赋值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureKind {
    Network,
    Timeout,
    RateLimited,
    SizeLimit,
    Parse,
}

impl FailureKind {
    pub(crate) fn status(self) -> &'static str {
        match self {
            Self::Network => "error",
            Self::Timeout => "timeout",
            Self::RateLimited => "rateLimited",
            Self::SizeLimit => "sizeLimit",
            Self::Parse => "parseError",
        }
    }
}

impl SearchContext<'_> {
    pub(crate) fn record_failure(&self, kind: FailureKind) {
        *self
            .failure_kind
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = Some(kind);
    }

    pub(crate) fn take_failure(&self) -> Option<FailureKind> {
        self.failure_kind
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_status_is_independent_of_display_text() {
        assert_eq!(FailureKind::SizeLimit.status(), "sizeLimit");
        assert_eq!(FailureKind::Parse.status(), "parseError");
        assert_eq!(FailureKind::Timeout.status(), "timeout");
        assert_eq!(FailureKind::Network.status(), "error");
        assert_eq!(FailureKind::RateLimited.status(), "rateLimited");
    }
}
