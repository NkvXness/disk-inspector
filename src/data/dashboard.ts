export type NavigationItem = {
  label: string;
  description: string;
  isActive?: boolean;
};

export type SummaryCard = {
  label: string;
  value: string;
  detail: string;
};

export type ResultPlaceholder = {
  name: string;
  detail: string;
  size: string;
};

export const navigationItems: NavigationItem[] = [
  {
    label: "Dashboard",
    description: "Scan overview",
    isActive: true,
  },
  {
    label: "Largest folders",
    description: "Coming soon",
  },
  {
    label: "Largest files",
    description: "Coming soon",
  },
  {
    label: "Reports",
    description: "Coming soon",
  },
];

export const summaryCards: SummaryCard[] = [
  {
    label: "Selected folder",
    value: "None",
    detail: "Folder selection starts on Day 8.",
  },
  {
    label: "Total size",
    value: "0 B",
    detail: "Waiting for scan results.",
  },
  {
    label: "Entries",
    value: "0",
    detail: "Files and directories will appear here.",
  },
];

export const resultPlaceholders: ResultPlaceholder[] = [
  {
    name: "Top folders",
    detail: "The largest direct child folders will be listed after scanning.",
    size: "-",
  },
  {
    name: "Top files",
    detail: "Large files and extensions will appear in later milestones.",
    size: "-",
  },
  {
    name: "Extension usage",
    detail: "File type statistics are planned after scanner data exists.",
    size: "-",
  },
];
