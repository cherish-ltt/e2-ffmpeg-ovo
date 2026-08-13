import { create } from "zustand";

import type { JobSnapshot, RuntimeInfo } from "../types";

interface AppState {
  files: string[];
  jobs: JobSnapshot[];
  runtime: RuntimeInfo | null;
  dark: boolean;
  addFiles: (paths: string[]) => void;
  removeFile: (path: string) => void;
  clearFiles: () => void;
  setJobs: (jobs: JobSnapshot[]) => void;
  upsertJob: (job: JobSnapshot) => void;
  removeFinishedJobs: () => void;
  setRuntime: (runtime: RuntimeInfo) => void;
  toggleTheme: () => void;
}

export const useAppStore = create<AppState>((set) => ({
  files: [],
  jobs: [],
  runtime: null,
  dark: window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false,
  addFiles: (paths) =>
    set((state) => ({
      files: Array.from(new Set([...state.files, ...paths])),
    })),
  removeFile: (path) => set((state) => ({ files: state.files.filter((file) => file !== path) })),
  clearFiles: () => set({ files: [] }),
  setJobs: (jobs) => set({ jobs }),
  upsertJob: (job) =>
    set((state) => {
      const exists = state.jobs.some((item) => item.id === job.id);
      return {
        jobs: exists
          ? state.jobs.map((item) => (item.id === job.id ? job : item))
          : [...state.jobs, job],
      };
    }),
  removeFinishedJobs: () =>
    set((state) => ({
      jobs: state.jobs.filter(
        (job) =>
          job.status.state !== "completed" &&
          job.status.state !== "failed" &&
          job.status.state !== "cancelled",
      ),
    })),
  setRuntime: (runtime) => set({ runtime }),
  toggleTheme: () => set((state) => ({ dark: !state.dark })),
}));
