import { navigationItems } from "../data/dashboard";

export function Sidebar() {
  return (
    <aside className="sidebar" aria-label="Primary navigation">
      <div>
        <p className="brand-mark">DI</p>
        <div className="brand-copy">
          <strong>Disk Inspector</strong>
          <span>Storage analysis</span>
        </div>
      </div>

      <nav className="nav-list">
        {navigationItems.map((item) => (
          <button
            key={item.label}
            type="button"
            className={item.isActive ? "nav-item active" : "nav-item"}
            disabled={!item.isActive}
          >
            <span>{item.label}</span>
            <small>{item.description}</small>
          </button>
        ))}
      </nav>

      <div className="sidebar-note">
        <span>Read-only mode</span>
        <p>Disk Inspector v1 is designed for inspection, not file changes.</p>
      </div>
    </aside>
  );
}
