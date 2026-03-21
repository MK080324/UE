use serde::Serialize;

use crate::error::AppResult;

#[derive(Debug, Serialize)]
pub struct PerfResponse {
    pub success: bool,
}

/// Receive frontend performance probe data and write to `.agents/perf-metrics.json` in dev mode.
#[tauri::command]
pub fn get_perf_metrics(metrics: String) -> AppResult<PerfResponse> {
    // In debug/dev mode, write metrics to .agents/perf-metrics.json for QA.
    #[cfg(debug_assertions)]
    {
        let agents_dir = std::path::Path::new(".agents");
        if !agents_dir.exists() {
            std::fs::create_dir_all(agents_dir)?;
        }
        std::fs::write(agents_dir.join("perf-metrics.json"), &metrics)?;
        tracing::debug!("Wrote perf metrics to .agents/perf-metrics.json");
    }

    Ok(PerfResponse { success: true })
}
