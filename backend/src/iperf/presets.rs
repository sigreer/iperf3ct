use serde_json::Value;

/// Build iperf3 command-line arguments from JSON configuration
pub fn build_iperf_args(args: &Value, server_address: &str) -> String {
    let mut cmd_args = vec!["-c".to_string(), server_address.to_string(), "-J".to_string()];

    if let Some(obj) = args.as_object() {
        // Protocol
        if let Some(proto) = obj.get("protocol").and_then(|v| v.as_str()) {
            if proto == "udp" {
                cmd_args.push("-u".to_string());
            }
        }

        // Duration
        if let Some(duration) = obj.get("duration").and_then(|v| v.as_i64()) {
            cmd_args.push("-t".to_string());
            cmd_args.push(duration.to_string());
        }

        // Parallel streams
        if let Some(parallel) = obj.get("parallel").and_then(|v| v.as_i64()) {
            if parallel > 1 {
                cmd_args.push("-P".to_string());
                cmd_args.push(parallel.to_string());
            }
        }

        // Bandwidth (for UDP)
        if let Some(bandwidth) = obj.get("bandwidth").and_then(|v| v.as_str()) {
            cmd_args.push("-b".to_string());
            cmd_args.push(bandwidth.to_string());
        }

        // Reverse mode (server sends, client receives)
        if let Some(reverse) = obj.get("reverse").and_then(|v| v.as_bool()) {
            if reverse {
                cmd_args.push("-R".to_string());
            }
        }

        // Bidirectional
        if let Some(bidir) = obj.get("bidirectional").and_then(|v| v.as_bool()) {
            if bidir {
                cmd_args.push("--bidir".to_string());
            }
        }

        // Port
        if let Some(port) = obj.get("port").and_then(|v| v.as_i64()) {
            cmd_args.push("-p".to_string());
            cmd_args.push(port.to_string());
        }

        // Window size / buffer
        if let Some(window) = obj.get("window").and_then(|v| v.as_str()) {
            cmd_args.push("-w".to_string());
            cmd_args.push(window.to_string());
        }

        // MSS (TCP maximum segment size)
        if let Some(mss) = obj.get("mss").and_then(|v| v.as_i64()) {
            cmd_args.push("-M".to_string());
            cmd_args.push(mss.to_string());
        }

        // No delay (disable Nagle's algorithm)
        if let Some(nodelay) = obj.get("nodelay").and_then(|v| v.as_bool()) {
            if nodelay {
                cmd_args.push("-N".to_string());
            }
        }

        // Interval for reporting
        if let Some(interval) = obj.get("interval").and_then(|v| v.as_f64()) {
            cmd_args.push("-i".to_string());
            cmd_args.push(interval.to_string());
        }

        // Bytes to transmit (instead of time)
        if let Some(bytes) = obj.get("bytes").and_then(|v| v.as_str()) {
            cmd_args.push("-n".to_string());
            cmd_args.push(bytes.to_string());
        }

        // Zero copy (sendfile)
        if let Some(zerocopy) = obj.get("zerocopy").and_then(|v| v.as_bool()) {
            if zerocopy {
                cmd_args.push("-Z".to_string());
            }
        }

        // Congestion control algorithm
        if let Some(congestion) = obj.get("congestion").and_then(|v| v.as_str()) {
            cmd_args.push("-C".to_string());
            cmd_args.push(congestion.to_string());
        }
    }

    cmd_args.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_basic_tcp_args() {
        let args = json!({
            "protocol": "tcp",
            "duration": 10
        });
        let result = build_iperf_args(&args, "192.168.1.1");
        assert!(result.contains("-c 192.168.1.1"));
        assert!(result.contains("-J"));
        assert!(result.contains("-t 10"));
        assert!(!result.contains("-u"));
    }

    #[test]
    fn test_udp_args() {
        let args = json!({
            "protocol": "udp",
            "duration": 10,
            "bandwidth": "1G"
        });
        let result = build_iperf_args(&args, "192.168.1.1");
        assert!(result.contains("-u"));
        assert!(result.contains("-b 1G"));
    }

    #[test]
    fn test_parallel_streams() {
        let args = json!({
            "protocol": "tcp",
            "duration": 10,
            "parallel": 4
        });
        let result = build_iperf_args(&args, "192.168.1.1");
        assert!(result.contains("-P 4"));
    }
}
