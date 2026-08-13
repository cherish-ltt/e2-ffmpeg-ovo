import { beforeEach, describe, expect, it } from "vitest";

import { useAppStore } from "./useAppStore";

describe("useAppStore", () => {
  beforeEach(() => {
    useAppStore.setState({
      files: [],
      jobs: [],
      runtime: null,
    });
  });

  it("添加文件时自动去重", () => {
    useAppStore.getState().addFiles(["a.mp4", "b.mp4", "a.mp4"]);
    expect(useAppStore.getState().files).toEqual(["a.mp4", "b.mp4"]);
  });

  it("任务快照按 ID 更新", () => {
    const job = {
      id: "1",
      label: "转换",
      created_at_ms: 1,
      status: { state: "queued" as const },
    };
    useAppStore.getState().upsertJob(job);
    useAppStore.getState().upsertJob({
      ...job,
      status: { state: "completed" as const, output: "out.mp4", duration_ms: 2 },
    });
    const jobs = useAppStore.getState().jobs;
    expect(jobs).toHaveLength(1);
    expect(jobs[0].status.state).toBe("completed");
  });
});
