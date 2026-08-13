import { invoke } from "@tauri-apps/api/core";

import type { JobSnapshot, MediaInfo, OperationRequest, RuntimeInfo } from "../types";

export function probeMedia(path: string): Promise<MediaInfo> {
  return invoke<MediaInfo>("probe_media", { path });
}

export function submitJob(request: OperationRequest): Promise<string> {
  return invoke<string>("submit_job", { request });
}

export function cancelJob(id: string): Promise<void> {
  return invoke<void>("cancel_job", { id });
}

export function listJobs(): Promise<JobSnapshot[]> {
  return invoke<JobSnapshot[]>("list_jobs");
}

export function clearCompleted(): Promise<void> {
  return invoke<void>("clear_completed");
}

export function runtimeInfo(): Promise<RuntimeInfo> {
  return invoke<RuntimeInfo>("runtime_info");
}
