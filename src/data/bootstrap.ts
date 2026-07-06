export type StatusCard = {
  title: string;
  value: string;
  description: string;
};

export const statusCards: StatusCard[] = [
  {
    title: "Frontend",
    value: "React + TypeScript",
    description: "Typed Vite application shell ready for product screens.",
  },
  {
    title: "Desktop",
    value: "Tauri v2",
    description: "Rust desktop wrapper configured for cross-platform builds.",
  },
  {
    title: "Safety",
    value: "Read-only v1",
    description: "Disk Inspector starts as a non-destructive analysis tool.",
  },
];
