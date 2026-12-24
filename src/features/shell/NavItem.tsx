import { Icon } from "../../components/icons";
import type { Section } from "../../sections";

interface NavItemProps {
  section: Section;
  active: boolean;
  onSelect: () => void;
}

/**
 * One sidebar entry. The label text is always in the DOM, so it is the accessible name
 * even when the sidebar is collapsed; the collapsed form shows it as a tooltip on hover
 * and on keyboard focus (see `.nav-label` in index.css). The active entry has
 * `aria-current="page"` and a bar marker, so it is not marked by colour alone (FR-001).
 */
export function NavItem({ section, active, onSelect }: NavItemProps) {
  return (
    <button
      type="button"
      className="nav-item"
      aria-current={active ? "page" : undefined}
      onClick={onSelect}
    >
      <Icon name={section.icon} />
      <span className="nav-label">{section.label}</span>
    </button>
  );
}
