import { invoke } from "@tauri-apps/api/core";

export interface PerfMetrics {
  fps: number;
  lastEditLatency: number;
  viewportGaps: number;
  visibleTokenCount: number;
  gradientElementCount: number;
  fileTreeNodeCount: number;
  commandPaletteVisible: boolean;
}

let lastFrameTime = 0;
let frameCount = 0;
let fps = 60;
let lastEditLatency = 0;
let rafId: number | null = null;
let intervalId: ReturnType<typeof setInterval> | null = null;

function measureFps(timestamp: number): void {
  if (lastFrameTime > 0) {
    frameCount++;
    const elapsed = timestamp - lastFrameTime;
    if (elapsed >= 1000) {
      fps = Math.round((frameCount * 1000) / elapsed);
      frameCount = 0;
      lastFrameTime = timestamp;
    }
  } else {
    lastFrameTime = timestamp;
  }
  rafId = requestAnimationFrame(measureFps);
}

export function recordEditLatency(latencyMs: number): void {
  lastEditLatency = latencyMs;
}

function collectMetrics(): PerfMetrics {
  const editorEl = document.querySelector(".cm-editor");
  const contentEl = editorEl?.querySelector(".cm-content");

  let visibleTokenCount = 0;
  if (contentEl) {
    visibleTokenCount = contentEl.querySelectorAll(
      ".cm-line span[class]",
    ).length;
  }

  const gradientElementCount = document.querySelectorAll(
    "[data-gradient]",
  ).length;

  const fileTreeNodes = document.querySelectorAll(".file-tree .tree-item");
  const fileTreeNodeCount = fileTreeNodes.length;

  const commandPaletteVisible =
    document.querySelector(".command-palette") !== null;

  const viewportGaps = 0;

  return {
    fps,
    lastEditLatency,
    viewportGaps,
    visibleTokenCount,
    gradientElementCount,
    fileTreeNodeCount,
    commandPaletteVisible,
  };
}

async function sendMetrics(): Promise<void> {
  const metrics = collectMetrics();
  try {
    await invoke("get_perf_metrics", {
      metrics: JSON.stringify(metrics),
    });
  } catch {
    // Silently ignore in case Rust side isn't ready
  }
}

export function startPerfProbe(): void {
  if (import.meta.env.DEV) {
    rafId = requestAnimationFrame(measureFps);
    intervalId = setInterval(sendMetrics, 2000);
  }
}

export function stopPerfProbe(): void {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  if (intervalId !== null) {
    clearInterval(intervalId);
    intervalId = null;
  }
}
