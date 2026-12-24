import { SECTIONS, type SectionId } from "../../sections";
import { NavItem } from "./NavItem";

interface SidebarProps {
  collapsed: boolean;
  activeSection: SectionId;
  onSelect: (id: SectionId) => void;
}

/** The persistent navigation area (FR-001, FR-008). Footer controls arrive with US2 and US3. */
export function Sidebar({ collapsed, activeSection, onSelect }: SidebarProps) {
  return (
    <aside className="sidebar glass-panel" data-collapsed={collapsed}>
      <div className="sidebar-brand">
        <span className="sidebar-name">Remora</span>
      </div>
      <nav aria-label="Main" className="sidebar-nav">
        {SECTIONS.map((section) => (
          <NavItem
            key={section.id}
            section={section}
            active={section.id === activeSection}
            onSelect={() => onSelect(section.id)}
          />
        ))}
      </nav>
      <div className="sidebar-footer" />
    </aside>
  );
}
