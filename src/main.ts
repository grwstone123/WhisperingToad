import { invoke } from "@tauri-apps/api/tauri";

type RunState = "pending" | "running" | "finished" | "failed";

type Project = {
  id: number;
  name: string;
  created_at: string;
  updated_at: string;
};

type ProfileInput = {
  name: string;
  start_url: string;
  include_params: string[];
  exclude_params: string[];
  max_urls: number;
  max_depth: number;
  concurrency: number;
};

type Profile = ProfileInput & {
  id: number;
  project_id: number;
  created_at: string;
  updated_at: string;
};

type Run = {
  id: number;
  project_id: number;
  profile_id: number;
  status: RunState;
  started_at: string;
  finished_at: string | null;
  pages_crawled: number;
  errors_count: number;
  notes_json: string;
};

type RunStatus = {
  run_id: number;
  status: RunState;
  pages_crawled: number;
  errors_count: number;
  started_at: string;
  finished_at: string | null;
};

type PageRecord = {
  id: number;
  url_normalized: string;
  status_code: number | null;
  title: string | null;
  h1: string | null;
  word_count: number;
  outlinks_count: number;
};

type IssueRecord = {
  id: number;
  page_id: number;
  code: string;
  severity: string;
  message: string;
};

type Paged<T> = {
  items: T[];
  total: number;
  page: number;
  page_size: number;
};

type ExportType = "pages" | "issues";

const state: {
  projects: Project[];
  selectedProjectId: number | null;
  selectedProfile: Profile | null;
  activeRun: Run | null;
  runStatus: RunStatus | null;
  activeTab: string;
  pagesPage: number;
  issuesPage: number;
} = {
  projects: [],
  selectedProjectId: null,
  selectedProfile: null,
  activeRun: null,
  runStatus: null,
  activeTab: "projects",
  pagesPage: 1,
  issuesPage: 1
};

const root = document.querySelector<HTMLDivElement>("#app");
if (!root) throw new Error("missing app root");

root.innerHTML = `
  <header>
    <h1>WhisperingToad</h1>
    <p>MVP crawler and issue scanner</p>
  </header>

  <nav class="tabs" id="tabs">
    <button data-tab="projects" class="tab active">Projects</button>
    <button data-tab="profile" class="tab">Crawl Config / Profile</button>
    <button data-tab="pages" class="tab">Pages</button>
    <button data-tab="issues" class="tab">Issues</button>
    <button data-tab="exports" class="tab">Exports</button>
  </nav>

  <section id="status-banner" class="status-banner">No run active</section>

  <main>
    <section id="tab-projects" class="panel active">
      <h2>Projects</h2>
      <form id="project-form" class="form-inline">
        <input id="project-name" placeholder="Project name" required />
        <button type="submit">Create</button>
      </form>
      <table>
        <thead><tr><th>ID</th><th>Name</th><th>Updated</th><th>Action</th></tr></thead>
        <tbody id="projects-body"></tbody>
      </table>
    </section>

    <section id="tab-profile" class="panel">
      <h2>Crawl Profile</h2>
      <p id="profile-project-info">Select a project first.</p>
      <form id="profile-form" class="stacked-form">
        <input id="profile-name" placeholder="Profile name" value="Default" required />
        <input id="start-url" placeholder="https://example.com" required />
        <label>Include params (comma-separated)<input id="include-params" /></label>
        <label>Exclude params (comma-separated)<input id="exclude-params" value="utm_source,utm_medium,utm_campaign" /></label>
        <label>Max URLs<input id="max-urls" type="number" min="1" value="5000" /></label>
        <label>Max Depth<input id="max-depth" type="number" min="0" value="4" /></label>
        <label>Concurrency<input id="concurrency" type="number" min="1" max="32" value="8" /></label>
        <button type="submit">Save Profile</button>
      </form>
      <div class="actions-row">
        <button id="start-run">Start Crawl Run</button>
      </div>
    </section>

    <section id="tab-pages" class="panel">
      <h2>Pages</h2>
      <form id="pages-filter" class="form-inline">
        <input id="pages-url-filter" placeholder="URL contains" />
        <input id="pages-status-filter" type="number" placeholder="Status code" />
        <button type="submit">Filter</button>
      </form>
      <table>
        <thead><tr><th>ID</th><th>Status</th><th>URL</th><th>Title</th><th>H1</th><th>Words</th></tr></thead>
        <tbody id="pages-body"></tbody>
      </table>
      <div class="pager">
        <button id="pages-prev">Prev</button>
        <span id="pages-page-label">Page 1</span>
        <button id="pages-next">Next</button>
      </div>
    </section>

    <section id="tab-issues" class="panel">
      <h2>Issues</h2>
      <form id="issues-filter" class="form-inline">
        <select id="issues-severity-filter">
          <option value="">All severities</option>
          <option value="high">High</option>
          <option value="medium">Medium</option>
          <option value="low">Low</option>
        </select>
        <input id="issues-code-filter" placeholder="Issue code" />
        <button type="submit">Filter</button>
      </form>
      <table>
        <thead><tr><th>ID</th><th>Page ID</th><th>Severity</th><th>Code</th><th>Message</th></tr></thead>
        <tbody id="issues-body"></tbody>
      </table>
      <div class="pager">
        <button id="issues-prev">Prev</button>
        <span id="issues-page-label">Page 1</span>
        <button id="issues-next">Next</button>
      </div>
    </section>

    <section id="tab-exports" class="panel">
      <h2>Exports</h2>
      <p>Export current run results to deterministic UTF-8 CSV files.</p>
      <div class="actions-row">
        <input id="export-path" placeholder="/tmp/pages.csv" />
        <button data-export="pages" class="export-btn">Export Pages CSV</button>
        <button data-export="issues" class="export-btn">Export Issues CSV</button>
      </div>
      <pre id="export-log">No export performed.</pre>
    </section>
  </main>
`;

function qs<T extends Element>(selector: string): T {
  const el = document.querySelector<T>(selector);
  if (!el) throw new Error(`Missing selector: ${selector}`);
  return el;
}

function setStatus(message: string): void {
  qs("#status-banner").textContent = message;
}

function switchTab(tab: string): void {
  state.activeTab = tab;
  document.querySelectorAll<HTMLButtonElement>(".tab").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.tab === tab);
  });
  document.querySelectorAll<HTMLElement>(".panel").forEach((panel) => {
    panel.classList.toggle("active", panel.id === `tab-${tab}`);
  });
}

async function loadProjects(): Promise<void> {
  state.projects = await invoke<Project[]>("list_projects");
  const body = qs("#projects-body");
  body.innerHTML = state.projects
    .map(
      (p) => `<tr>
        <td>${p.id}</td><td>${p.name}</td><td>${new Date(p.updated_at).toLocaleString()}</td>
        <td><button data-project-id="${p.id}" class="select-project">Select</button></td>
      </tr>`
    )
    .join("");

  document.querySelectorAll<HTMLButtonElement>(".select-project").forEach((button) => {
    button.onclick = async () => {
      const id = Number(button.dataset.projectId);
      state.selectedProjectId = id;
      state.selectedProfile = null;
      state.activeRun = null;
      state.runStatus = null;
      qs("#profile-project-info").textContent = `Selected project #${id}`;
      setStatus(`Project #${id} selected.`);
      switchTab("profile");
    };
  });
}

function toList(raw: string): string[] {
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
}

async function saveProfile(event: Event): Promise<void> {
  event.preventDefault();
  if (!state.selectedProjectId) {
    setStatus("Select a project before creating a profile.");
    return;
  }

  const payload: ProfileInput = {
    name: (qs<HTMLInputElement>("#profile-name").value || "Default").trim(),
    start_url: qs<HTMLInputElement>("#start-url").value.trim(),
    include_params: toList(qs<HTMLInputElement>("#include-params").value),
    exclude_params: toList(qs<HTMLInputElement>("#exclude-params").value),
    max_urls: Number(qs<HTMLInputElement>("#max-urls").value || 5000),
    max_depth: Number(qs<HTMLInputElement>("#max-depth").value || 4),
    concurrency: Number(qs<HTMLInputElement>("#concurrency").value || 8)
  };

  state.selectedProfile = await invoke<Profile>("create_profile", {
    projectId: state.selectedProjectId,
    profileInput: payload
  });
  setStatus(`Profile #${state.selectedProfile.id} saved.`);
}

async function startRun(): Promise<void> {
  if (!state.selectedProjectId || !state.selectedProfile) {
    setStatus("Create a profile before starting a run.");
    return;
  }

  state.activeRun = await invoke<Run>("start_run", {
    projectId: state.selectedProjectId,
    profileId: state.selectedProfile.id
  });
  setStatus(`Run #${state.activeRun.id} started.`);
}

async function pollRun(): Promise<void> {
  if (!state.activeRun) return;
  try {
    state.runStatus = await invoke<RunStatus>("get_run_status", { runId: state.activeRun.id });
    setStatus(
      `Run #${state.runStatus.run_id}: ${state.runStatus.status} | pages: ${state.runStatus.pages_crawled} | errors: ${state.runStatus.errors_count}`
    );
    if (state.runStatus.status === "finished" || state.runStatus.status === "failed") {
      await loadPages();
      await loadIssues();
    }
  } catch (err) {
    console.error(err);
  }
}

async function loadPages(event?: Event): Promise<void> {
  event?.preventDefault();
  if (!state.activeRun) return;

  const response = await invoke<Paged<PageRecord>>("list_pages", {
    runId: state.activeRun.id,
    filters: {
      status_code: qs<HTMLInputElement>("#pages-status-filter").value
        ? Number(qs<HTMLInputElement>("#pages-status-filter").value)
        : null,
      url_contains: qs<HTMLInputElement>("#pages-url-filter").value || null
    },
    page: state.pagesPage,
    pageSize: 50
  });

  qs("#pages-page-label").textContent = `Page ${response.page} / ${Math.max(1, Math.ceil(response.total / response.page_size))}`;
  qs("#pages-body").innerHTML = response.items
    .map(
      (p) => `<tr>
      <td>${p.id}</td>
      <td>${p.status_code ?? "-"}</td>
      <td title="${p.url_normalized}">${p.url_normalized}</td>
      <td>${p.title ?? ""}</td>
      <td>${p.h1 ?? ""}</td>
      <td>${p.word_count}</td>
    </tr>`
    )
    .join("");
}

async function loadIssues(event?: Event): Promise<void> {
  event?.preventDefault();
  if (!state.activeRun) return;

  const response = await invoke<Paged<IssueRecord>>("list_issues", {
    runId: state.activeRun.id,
    filters: {
      severity: qs<HTMLSelectElement>("#issues-severity-filter").value || null,
      code: qs<HTMLInputElement>("#issues-code-filter").value || null
    },
    page: state.issuesPage,
    pageSize: 50
  });

  qs("#issues-page-label").textContent = `Page ${response.page} / ${Math.max(1, Math.ceil(response.total / response.page_size))}`;
  qs("#issues-body").innerHTML = response.items
    .map(
      (i) => `<tr>
      <td>${i.id}</td>
      <td>${i.page_id}</td>
      <td>${i.severity}</td>
      <td>${i.code}</td>
      <td>${i.message}</td>
    </tr>`
    )
    .join("");
}

async function exportCsv(exportType: ExportType): Promise<void> {
  if (!state.activeRun) {
    setStatus("Run a crawl before exporting.");
    return;
  }

  const path = qs<HTMLInputElement>("#export-path").value.trim();
  if (!path) {
    setStatus("Set an export file path first.");
    return;
  }

  const result = await invoke<{ path: string; rows: number }>("export_csv", {
    runId: state.activeRun.id,
    exportType,
    destinationPath: path
  });

  qs("#export-log").textContent = `Exported ${result.rows} row(s) to ${result.path}`;
}

function wireEvents(): void {
  document.querySelectorAll<HTMLButtonElement>(".tab").forEach((button) => {
    button.onclick = () => switchTab(button.dataset.tab || "projects");
  });

  qs("#project-form").addEventListener("submit", async (event) => {
    event.preventDefault();
    const name = qs<HTMLInputElement>("#project-name").value.trim();
    if (!name) return;

    await invoke("create_project", { name });
    qs<HTMLInputElement>("#project-name").value = "";
    await loadProjects();
    setStatus(`Project \"${name}\" created.`);
  });

  qs("#profile-form").addEventListener("submit", (event) => {
    void saveProfile(event);
  });

  qs("#start-run").addEventListener("click", () => {
    void startRun();
  });

  qs("#pages-filter").addEventListener("submit", (event) => {
    state.pagesPage = 1;
    void loadPages(event);
  });

  qs("#issues-filter").addEventListener("submit", (event) => {
    state.issuesPage = 1;
    void loadIssues(event);
  });

  qs("#pages-prev").addEventListener("click", () => {
    state.pagesPage = Math.max(1, state.pagesPage - 1);
    void loadPages();
  });
  qs("#pages-next").addEventListener("click", () => {
    state.pagesPage += 1;
    void loadPages();
  });

  qs("#issues-prev").addEventListener("click", () => {
    state.issuesPage = Math.max(1, state.issuesPage - 1);
    void loadIssues();
  });
  qs("#issues-next").addEventListener("click", () => {
    state.issuesPage += 1;
    void loadIssues();
  });

  document.querySelectorAll<HTMLButtonElement>(".export-btn").forEach((button) => {
    button.onclick = () => {
      const mode = (button.dataset.export || "pages") as ExportType;
      void exportCsv(mode);
    };
  });
}

wireEvents();
void loadProjects();
setInterval(() => {
  void pollRun();
}, 1500);
