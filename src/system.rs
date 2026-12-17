use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    pub app_version: &'static str,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub uptime_seconds: Option<f64>,
    pub host_memory_total_bytes: Option<u64>,
    pub host_memory_available_bytes: Option<u64>,
    pub process_rss_bytes: Option<u64>,
}

pub async fn collect() -> SystemInfo {
    let uptime = tokio::fs::read_to_string("/proc/uptime")
        .await
        .ok()
        .and_then(|value| value.split_whitespace().next()?.parse::<f64>().ok());
    let meminfo = tokio::fs::read_to_string("/proc/meminfo").await.ok();
    let (memory_total, memory_available) = meminfo
        .as_deref()
        .map(parse_meminfo)
        .unwrap_or((None, None));
    let status = tokio::fs::read_to_string("/proc/self/status").await.ok();
    let process_rss = status.as_deref().and_then(parse_rss);

    SystemInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        operating_system: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        uptime_seconds: uptime,
        host_memory_total_bytes: memory_total,
        host_memory_available_bytes: memory_available,
        process_rss_bytes: process_rss,
    }
}

fn parse_meminfo(raw: &str) -> (Option<u64>, Option<u64>) {
    let mut total = None;
    let mut available = None;

    for line in raw.lines() {
        let mut fields = line.split_whitespace();
        let key = fields.next().unwrap_or_default();
        let value = fields.next().and_then(|value| value.parse::<u64>().ok());
        let bytes = value.map(|kb| kb.saturating_mul(1024));

        match key {
            "MemTotal:" => total = bytes,
            "MemAvailable:" => available = bytes,
            _ => {}
        }
    }

    (total, available)
}

fn parse_rss(raw: &str) -> Option<u64> {
    raw.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        if fields.next()? != "VmRSS:" {
            return None;
        }
        fields
            .next()?
            .parse::<u64>()
            .ok()
            .map(|kb| kb.saturating_mul(1024))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_linux_meminfo() {
        let input = "MemTotal:       1000 kB\nMemAvailable:    400 kB\n";
        assert_eq!(parse_meminfo(input), (Some(1_024_000), Some(409_600)));
    }

    #[test]
    fn parses_process_rss() {
        assert_eq!(
            parse_rss("Name:\ttest\nVmRSS:\t42 kB\n"),
            Some(43_008)
        );
    }
}
