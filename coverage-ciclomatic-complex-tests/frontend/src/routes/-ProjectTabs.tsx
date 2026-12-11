import type { ReactNode } from "react";
import { PROJECT_LABELS } from "../features/reports/labels";
import { PROJECTS, type Project } from "../features/reports/types";

type Props = { readonly current: Project; readonly link: (project: Project, label: string) => ReactNode };

export function ProjectTabs({ current, link }: Props) {
  return (
    <nav aria-label="Project" className="tabs">
      {PROJECTS.map((p) => (
        <span key={p} className={p === current ? "tab tab-active" : "tab"}>
          {link(p, PROJECT_LABELS[p])}
        </span>
      ))}
    </nav>
  );
}
