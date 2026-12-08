use anyhow::bail;

/// 客户端传输策略。服务端只负责校验、存储与下发，不解释运行期行为。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportProfile {
    Auto,
    Throughput,
    Stability,
    RelayOnly,
}

impl TransportProfile {
    #[cfg(test)]
    pub const ALL: [Self; 4] = [
        Self::Auto,
        Self::Throughput,
        Self::Stability,
        Self::RelayOnly,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Throughput => "throughput",
            Self::Stability => "stability",
            Self::RelayOnly => "relay_only",
        }
    }

    pub fn parse(value: &str) -> anyhow::Result<Self> {
        match value.trim() {
            "auto" => Ok(Self::Auto),
            "throughput" => Ok(Self::Throughput),
            "stability" => Ok(Self::Stability),
            "relay_only" => Ok(Self::RelayOnly),
            other => bail!(
                "transport_profile 只能是 auto、throughput、stability 或 relay_only，收到 {other:?}"
            ),
        }
    }
}

/// 传输层覆盖项，留空表示跟随 `transport_profile`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreferTransport {
    Auto,
    Quic,
    Tcp,
}

impl PreferTransport {
    #[cfg(test)]
    pub const ALL: [Self; 3] = [Self::Auto, Self::Quic, Self::Tcp];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Quic => "quic",
            Self::Tcp => "tcp",
        }
    }

    pub fn parse(value: &str) -> anyhow::Result<Self> {
        match value.trim() {
            "auto" => Ok(Self::Auto),
            "quic" => Ok(Self::Quic),
            "tcp" => Ok(Self::Tcp),
            other => bail!("prefer_transport 只能是 auto、quic 或 tcp，收到 {other:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_round_trip() {
        for profile in TransportProfile::ALL {
            assert_eq!(
                TransportProfile::parse(profile.as_str()).unwrap(),
                profile,
                "{}",
                profile.as_str()
            );
        }
        for prefer in PreferTransport::ALL {
            assert_eq!(
                PreferTransport::parse(prefer.as_str()).unwrap(),
                prefer,
                "{}",
                prefer.as_str()
            );
        }
    }

    #[test]
    fn profile_parsing_trims_and_rejects_unknown_values() {
        assert_eq!(
            TransportProfile::parse("  relay_only ").unwrap(),
            TransportProfile::RelayOnly
        );
        assert!(TransportProfile::parse("fast").is_err());
        assert!(TransportProfile::parse("").is_err());
        assert!(PreferTransport::parse("udp").is_err());
    }
}
