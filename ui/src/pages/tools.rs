use leptos::*;
use leptos_meta::*;

#[component]
pub fn ToolsPage() -> impl IntoView {
    let (concurrency, set_concurrency) = create_signal(64i32);
    let (avg_latency_ms, set_avg_latency_ms) = create_signal(5.0f64);
    let (sla_pct, set_sla_pct) = create_signal(99.95f64);
    let (mb_per_sec, set_mb_per_sec) = create_signal(125.0f64);
    let (raft_nodes, set_raft_nodes) = create_signal(5u32);

    let format_duration = |secs: f64| -> String {
        if secs < 60.0 {
            format!("{:.2} s", secs)
        } else if secs < 3600.0 {
            format!("{:.1} min", secs / 60.0)
        } else {
            format!("{:.2} hrs", secs / 3600.0)
        }
    };

    let latencies = vec![
        ("L1 Cache Reference", 0.5, "0.5 ns", "0.5 seconds", "Fastest CPU register/cache access"),
        ("Branch Mispredict", 5.0, "5 ns", "5 seconds", "CPU pipeline stall & flush"),
        ("L2 Cache Reference", 7.0, "7 ns", "7 seconds", "14x slower than L1 cache"),
        ("Mutex Lock / Unlock", 25.0, "25 ns", "25 seconds", "OS synchronization overhead"),
        ("Main Memory Reference", 100.0, "100 ns", "1.6 minutes", "DRAM bus latency"),
        ("Snappy/Zstd Compress 1KB", 2_000.0, "2 µs", "33 minutes", "In-memory streaming compression"),
        ("Send 1KB over 1Gbps Network", 10_000.0, "10 µs", "2.7 hours", "Local gigabit network transmission"),
        ("SSD NVMe Random Read", 150_000.0, "150 µs", "1.7 days", "Flash memory controller latency"),
        ("Read 1MB Sequentially Memory", 250_000.0, "250 µs", "2.9 days", "High-bandwidth DDR memory copy"),
        ("Round Trip in Same Datacenter", 500_000.0, "500 µs", "5.8 days", "Switched local datacenter rack RTT"),
        ("Read 1MB Sequentially from SSD", 1_000_000.0, "1 ms", "11.6 days", "Sequential PCIe NVMe disk read"),
        ("Send Packet SF to NY (Cross-US)", 40_000_000.0, "40 ms", "1.3 years", "Speed-of-light fiber optic transit"),
        ("Send Packet CA to Netherlands & back", 150_000_000.0, "150 ms", "4.8 years", "Intercontinental undersea cable"),
    ];

    let calc_qps = move || {
        let conc = concurrency.get() as f64;
        let lat_sec = avg_latency_ms.get() / 1000.0;
        if lat_sec > 0.0 {
            (conc / lat_sec).round() as u64
        } else {
            0
        }
    };

    let profile_res = use_context::<Resource<(), domain::models::SiteProfile>>();

    view! {
        <Title text=move || {
            let name = profile_res.and_then(|r| r.get()).map(|p| p.short_name).unwrap_or_else(|| "Dev".to_string());
            format!("Systems Engineering Tools & Benchmarks - {}", name)
        }/>
        <Meta name="description" content="Interactive latency numbers every programmer should know, human-scale time visualizer, and Little's Law throughput calculator."/>
        
        <div class="page-section container animate-fade-in" style="max-width: 1000px; padding-top: 2rem;">
            <div class="section-header" style="text-align: left; margin-bottom: 2.5rem;">
                <span class="section-label">"Systems Benchmarks & Tools"</span>
                <h1 class="page-title" style="margin-bottom: 0.5rem;">"Latency Numbers Every Programmer Should Know"</h1>
                <p class="section-subtitle" style="margin: 0;">
                    "Interactive systems engineering metrics, human-time analogies, and throughput capacity sizing."
                </p>
            </div>

            <div class="glass-panel" style="padding: 2rem; margin-bottom: 2.5rem; border-radius: var(--radius-lg);">
                <div style="margin-bottom: 1.5rem;">
                    <h2 style="font-size: 1.25rem; font-weight: 700; color: var(--text-main); margin-bottom: 0.25rem;">
                        "⏱️ The Human Scale Analogy"
                    </h2>
                    <p style="font-size: 0.9rem; color: var(--text-secondary); margin: 0;">
                        "If 1 CPU cycle (0.5 ns) took exactly 1 second in human perception, how long would other computer operations take?"
                    </p>
                </div>

                <div class="latency-list" style="display: flex; flex-direction: column; gap: 0.85rem;">
                    {latencies.into_iter().map(|(name, ns, raw_str, human_str, desc): (&str, f64, &str, &str, &str)| {
                        let log_val = ns.log10();
                        let min_log = (0.5f64).log10();
                        let max_log = (150_000_000.0f64).log10();
                        let pct = ((log_val - min_log) / (max_log - min_log) * 100.0).clamp(3.0, 100.0);

                        view! {
                            <div style="background: rgba(255, 255, 255, 0.02); border: 1px solid var(--border); border-radius: var(--radius-md); padding: 1rem;">
                                <div style="display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: 0.5rem; flex-wrap: wrap; gap: 0.5rem;">
                                    <div>
                                        <span style="font-weight: 600; color: var(--text-main); font-size: 0.95rem;">{name}</span>
                                        <span style="display: block; font-size: 0.8rem; color: var(--text-tertiary);">{desc}</span>
                                    </div>
                                    <div style="text-align: right;">
                                        <span class="tag" style="font-family: var(--font-mono); font-weight: bold; background: rgba(59, 130, 246, 0.15); color: var(--accent);">{raw_str}</span>
                                        <span style="display: block; font-size: 0.85rem; font-weight: 600; color: #f59e0b; margin-top: 2px;">
                                            "≈ " {human_str}
                                        </span>
                                    </div>
                                </div>
                                <div style="width: 100%; height: 6px; background: var(--bg-tertiary); border-radius: 3px; overflow: hidden;">
                                    <div style=format!("width: {}%; height: 100%; background: linear-gradient(90deg, #3b82f6, #8b5cf6, #ef4444); border-radius: 3px;", pct)></div>
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            <div class="glass-panel" style="padding: 2rem; border-radius: var(--radius-lg);">
                <div class="section-header" style="text-align: left; margin-bottom: 1.5rem;">
                    <span class="section-label">"Capacity Planning"</span>
                    <h2 style="font-size: 1.25rem; font-weight: 700; color: var(--text-main); margin-bottom: 0.25rem;">
                        "⚡ Throughput & Concurrency Sizer (Little's Law)"
                    </h2>
                    <p style="font-size: 0.9rem; color: var(--text-secondary); margin: 0;">
                        "Estimate maximum theoretical requests per second (QPS) based on concurrent worker threads and service latency."
                    </p>
                </div>

                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 1.5rem; margin-bottom: 1.5rem;">
                    <div>
                        <label style="display: block; font-weight: 600; font-size: 0.85rem; margin-bottom: 0.5rem; color: var(--text-secondary);">
                            "Concurrent Worker Tasks / Connections: " <span style="color: var(--accent); font-weight: bold;">{move || concurrency.get()}</span>
                        </label>
                        <input 
                            type="range" 
                            min="1" 
                            max="1024" 
                            step="1" 
                            style="width: 100%;"
                            prop:value=concurrency
                            on:input=move |ev| {
                                if let Ok(val) = event_target_value(&ev).parse::<i32>() {
                                    set_concurrency.set(val);
                                }
                            }
                        />
                    </div>

                    <div>
                        <label style="display: block; font-weight: 600; font-size: 0.85rem; margin-bottom: 0.5rem; color: var(--text-secondary);">
                            "Average Request Latency (ms): " <span style="color: var(--accent); font-weight: bold;">{move || format!("{:.1} ms", avg_latency_ms.get())}</span>
                        </label>
                        <input 
                            type="range" 
                            min="0.5" 
                            max="500.0" 
                            step="0.5" 
                            style="width: 100%;"
                            prop:value=avg_latency_ms
                            on:input=move |ev| {
                                if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                    set_avg_latency_ms.set(val);
                                }
                            }
                        />
                    </div>
                </div>

                <div style="background: rgba(59, 130, 246, 0.1); border: 1px solid rgba(59, 130, 246, 0.3); border-radius: var(--radius-md); padding: 1.5rem; display: flex; justify-content: space-around; align-items: center; flex-wrap: wrap; gap: 1rem; text-align: center;">
                    <div>
                        <span style="display: block; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Theoretical Maximum"</span>
                        <span style="font-size: 2.25rem; font-weight: 800; color: var(--accent); font-family: var(--font-mono);">
                            {move || format!("{} QPS", calc_qps())}
                        </span>
                    </div>

                    <div>
                        <span style="display: block; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Estimated Saturation"</span>
                        <span style="font-size: 1.1rem; font-weight: 600; color: var(--text-main);">
                            {move || if avg_latency_ms.get() < 2.0 { "⚡ In-Memory / CPU Bound" } else if avg_latency_ms.get() < 20.0 { "💾 Disk / Fast Database I/O" } else { "🌐 Network / Microservice Bound" }}
                        </span>
                    </div>
                </div>
            </div>

            <div class="glass-panel" style="padding: 2rem; margin-top: 2.5rem; border-radius: var(--radius-lg);">
                <div class="section-header" style="text-align: left; margin-bottom: 1.5rem;">
                    <span class="section-label">"Reliability Engineering"</span>
                    <h2 style="font-size: 1.25rem; font-weight: 700; color: var(--text-main); margin-bottom: 0.25rem;">
                        "🛡️ Availability & SLA Error Budget Calculator"
                    </h2>
                    <p style="font-size: 0.9rem; color: var(--text-secondary); margin: 0;">
                        "Calculate maximum allowable downtime across daily, monthly, and yearly error budgets for a target availability SLO."
                    </p>
                </div>

                <div style="display: flex; gap: 0.5rem; flex-wrap: wrap; margin-bottom: 1.5rem;">
                    {[99.0, 99.9, 99.95, 99.99, 99.999].into_iter().map(|preset| view! {
                        <button
                            type="button"
                            class="btn btn-secondary"
                            style="font-family: var(--font-mono); font-size: 0.85rem;"
                            on:click=move |_| set_sla_pct.set(preset)
                        >
                            {format!("{}%", preset)}
                        </button>
                    }).collect_view()}
                </div>

                <div style="background: rgba(16, 185, 129, 0.08); border: 1px solid rgba(16, 185, 129, 0.3); border-radius: var(--radius-md); padding: 1.5rem; display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 1rem; text-align: center;">
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Target SLO"</span>
                        <span style="font-size: 1.5rem; font-weight: 800; color: #10b981; font-family: var(--font-mono);">
                            {move || format!("{:.3}%", sla_pct.get())}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Daily Budget"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format_duration(86_400.0 * (1.0 - sla_pct.get() / 100.0))}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Monthly Budget (30d)"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format_duration(2_592_000.0 * (1.0 - sla_pct.get() / 100.0))}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Yearly Budget (365d)"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format_duration(31_536_000.0 * (1.0 - sla_pct.get() / 100.0))}
                        </span>
                    </div>
                </div>
            </div>

            <div class="glass-panel" style="padding: 2rem; margin-top: 2.5rem; border-radius: var(--radius-lg);">
                <div class="section-header" style="text-align: left; margin-bottom: 1.5rem;">
                    <span class="section-label">"Data Volume & Network Sizing"</span>
                    <h2 style="font-size: 1.25rem; font-weight: 700; color: var(--text-main); margin-bottom: 0.25rem;">
                        "📡 Bandwidth & Storage Throughput Converter"
                    </h2>
                    <p style="font-size: 0.9rem; color: var(--text-secondary); margin: 0;">
                        "Convert sustained ingestion or egress throughput (MB/s) into network link utilization and daily/monthly storage volume."
                    </p>
                </div>

                <div style="margin-bottom: 1.5rem;">
                    <label style="display: block; font-weight: 600; font-size: 0.85rem; margin-bottom: 0.5rem; color: var(--text-secondary);">
                        "Sustained Throughput (MB/s): " <span style="color: var(--accent); font-weight: bold;">{move || format!("{:.1} MB/s", mb_per_sec.get())}</span>
                    </label>
                    <input
                        type="range"
                        min="1"
                        max="2500"
                        step="1"
                        style="width: 100%;"
                        prop:value=mb_per_sec
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<f64>() {
                                set_mb_per_sec.set(val);
                            }
                        }
                    />
                </div>

                <div style="background: rgba(139, 92, 246, 0.08); border: 1px solid rgba(139, 92, 246, 0.3); border-radius: var(--radius-md); padding: 1.5rem; display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 1rem; text-align: center;">
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Network Link"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: #8b5cf6; font-family: var(--font-mono);">
                            {move || format!("{:.2} Gbps", mb_per_sec.get() * 8.0 / 1000.0)}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Hourly Volume"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format!("{:.1} GB/hr", mb_per_sec.get() * 3.6)}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Daily Volume"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format!("{:.2} TB/day", mb_per_sec.get() * 86.4 / 1000.0)}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Monthly Volume (30d)"</span>
                        <span style="font-size: 1.35rem; font-weight: 700; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format!("{:.1} TB/mo", mb_per_sec.get() * 86.4 * 30.0 / 1000.0)}
                        </span>
                    </div>
                </div>
            </div>

            <div class="glass-panel" style="padding: 2rem; margin-top: 2.5rem; border-radius: var(--radius-lg);">
                <div class="section-header" style="text-align: left; margin-bottom: 1.5rem;">
                    <span class="section-label">"Distributed Consensus"</span>
                    <h2 style="font-size: 1.25rem; font-weight: 700; color: var(--text-main); margin-bottom: 0.25rem;">
                        "🏛️ Raft Cluster Quorum & Fault Tolerance Planner"
                    </h2>
                    <p style="font-size: 0.9rem; color: var(--text-secondary); margin: 0;">
                        "Size a Raft/Paxos consensus cluster to inspect strict majority quorum, maximum simultaneous node failures tolerated, and even-node split-brain risks."
                    </p>
                </div>

                <div style="margin-bottom: 1.5rem;">
                    <label style="display: block; font-weight: 600; font-size: 0.85rem; margin-bottom: 0.5rem; color: var(--text-secondary);">
                        "Cluster Size (N voting nodes): " <span style="color: var(--accent); font-weight: bold;">{move || raft_nodes.get()}</span>
                    </label>
                    <input
                        type="range"
                        min="1"
                        max="15"
                        step="1"
                        style="width: 100%;"
                        prop:value=raft_nodes
                        on:input=move |ev| {
                            if let Ok(val) = event_target_value(&ev).parse::<u32>() {
                                set_raft_nodes.set(val);
                            }
                        }
                    />
                </div>

                <div style="background: rgba(245, 158, 11, 0.08); border: 1px solid rgba(245, 158, 11, 0.3); border-radius: var(--radius-md); padding: 1.5rem; display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 1rem; text-align: center;">
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Write/Read Quorum"</span>
                        <span style="font-size: 1.5rem; font-weight: 800; color: #f59e0b; font-family: var(--font-mono);">
                            {move || format!("{}/{}", raft_nodes.get() / 2 + 1, raft_nodes.get())}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Tolerated Failures"</span>
                        <span style="font-size: 1.5rem; font-weight: 800; color: var(--text-main); font-family: var(--font-mono);">
                            {move || format!("{} node(s)", raft_nodes.get().saturating_sub(1) / 2)}
                        </span>
                    </div>
                    <div>
                        <span style="display: block; font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary);">"Topology Health"</span>
                        <span style="font-size: 1rem; font-weight: 600; color: var(--text-main);">
                            {move || {
                                let n = raft_nodes.get();
                                if n == 1 {
                                    "⚠️ Single Point of Failure"
                                } else if n % 2 == 0 {
                                    "⚠️ Even Count (Use N-1 or N+1)"
                                } else {
                                    "✅ Optimal Odd Quorum"
                                }
                            }}
                        </span>
                    </div>
                </div>
            </div>
        </div>
    }
}

