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
  profiles: Profile[];
  selectedProjectId: number | null;
  selectedProfileId: number | null;
  activeRun: Run | null;
  runStatus: RunStatus | null;
  activeTab: string;
  pagesPage: number;
  issuesPage: number;
} = {
  projects: [],
  profiles: [],
  selectedProjectId: null,
  selectedProfileId: null,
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
    <button data-tab="profile" class="tab">Crawl Setup</button>
    <button data-tab="pages" class="tab">Pages</button>
    <button data-tab="issues" class="tab">Issues</button>
    <button data-tab="exports" class="tab">Exports</button>
  </nav>

  <section id="status-banner" class="status-banner">No run active</section>

  <main>
    <section id="tab-projects" class="panel active">
      <h2>Projects</h2>
      <p class="hint">Create a project first. Profiles and runs are scoped to a selected project.</p>
      <form id="project-form" class="form-inline">
        <input id="project-name" placeholder="Project name" required />
        <button type="submit">Create Project</button>
      </form>
      <table>
        <thead><tr><th>ID</th><th>Name</th><th>Updated</th><th>Action</th></tr></thead>
        <tbody id="projects-body"></tbody>
      </table>
    </section>

    <section id="tab-profile" class="panel">
      <h2>Crawl Setup</h2>
      <div class="setup-card">
        <strong>Setup steps</strong>
        <ol>
          <li>Select a project.</li>
          <li>Create a new profile or pick an existing one.</li>
          <li>Start crawl run using the selected profile.</li>
        </ol>
      </div>

      <p id="profile-project-info">Select a project from the Projects tab first.</p>

      <div class="profile-toolbar">
        <label>
          Saved profiles
          <select id="profile-select">
            <option value="">No profile selected</option>
          </select>
        </label>
        <button id="refresh-profiles" type="button">Refresh Profiles</button>
        <button id="clear-profile-form" type="button">New Profile Form</button>
      </div>

      <form id="profile-form" class="stacked-form">
        <label>
          Profile name
          <input id="profile-name" placeholder="Default" value="Default" required />
          <span class="field-hint">Use clear names, e.g. \"Marketing Site - Full Crawl\".</span>
        </label>

        <label>
          Start URL
          <input id="start-url" placeholder="https://example.com" required />
          <span class="field-hint">Crawl starts here and stays on the same host.</span>
        </label>

        <label>
          Include query parameters (comma-separated)
          <input id="include-params" placeholder="id,lang" />
          <span class="field-hint">If set, only these query params are kept during URL normalization.</span>
        </label>

        <label>
          Exclude query parameters (comma-separated)
          <input id="exclude-params" value="utm_source,utm_medium,utm_campaign" />
          <span class="field-hint">Ignored when include list is set.</span>
        </label>

        <label>
          Max URLs
          <input id="max-urls" type="number" min="1" value="5000" />
          <span class="field-hint">Hard cap for pages visited in one run.</span>
        </label>

        <label>
          Max depth
          <input id="max-depth" type="number" min="0" value="4" />
          <span class="field-hint">0 = only start URL, 1 = direct links, etc.</span>
        </label>

        <label>
          Concurrency
          <input id="concurrency" type="number" min="1" max="32" value="8" />
          <span class="field-hint">Parallel requests. Start low if target site is sensitive.</span>
        </label>
      </form>

      <div class="actions-row">
        <button id="save-new-profile" type="button">Save as New Profile</button>
        <button id="update-profile" type="button">Update Selected Profile</button>
        <button id="start-run" type="button" class="primary">Start Crawl Run</button>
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
        <button id="pages-prev" type="button">Prev</button>
        <span id="pages-page-label">Page 1</span>
        <button id="pages-next" type="button">Next</button>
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
        <button id="issues-prev" type="button">Prev</button>
        <span id="issues-page-label">Page 1</span>
        <button id="issues-next" type="button">Next</button>
      </div>
    </section>

    <section id="tab-exports" class="panel">
      <h2>Exports</h2>
      <p>Export current run results to deterministic UTF-8 CSV files.</p>
      <div class="actions-row">
        <input id="export-path" placeholder="/tmp/pages.csv" />
        <button data-export="pages" class="export-btn" type="button">Export Pages CSV</button>
        <button data-export="issues" class="export-btn" type="button">Export Issues CSV</button>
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

function toList(raw: string): string[] {
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
}

function setProfileForm(profile?: Profile): void {
  if (!profile) {
    qs<HTMLInputElement>("#profile-name").value = "Default";
    qs<HTMLInputElement>("#start-url").value = "";
    qs<HTMLInputElement>("#include-params").value = "";
    qs<HTMLInputElement>("#exclude-params").value = "utm_source,utm_medium,utm_campaign";
    qs<HTMLInputElement>("#max-urls").value = "5000";
    qs<HTMLInputElement>("#max-depth").value = "4";
    qs<HTMLInputElement>("#concurrency").value = "8";
    return;
  }

  qs<HTMLInputElement>("#profile-name").value = profile.name;
  qs<HTMLInputElement>("#start-url").value = profile.start_url;
  qs<HTMLInputElement>("#include-params").value = profile.include_params.join(",");
  qs<HTMLInputElement>("#exclude-params").value = profile.exclude_params.join(",");
  qs<HTMLInputElement>("#max-urls").value = String(profile.max_urls);
  qs<HTMLInputElement>("#max-depth").value = String(profile.max_depth);
  qs<HTMLInputElement>("#concurrency").value = String(profile.concurrency);
}

function buildProfileInput(): ProfileInput {
  return {
    name: (qs<HTMLInputElement>("#profile-name").value || "Default").trim(),
    start_url: qs<HTMLInputElement>("#start-url").value.trim(),
    include_params: toList(qs<HTMLInputElement>("#include-params").value),
    exclude_params: toList(qs<HTMLInputElement>("#exclude-params").value),
    max_urls: Number(qs<HTMLInputElement>("#max-urls").value || 5000),
    max_depth: Number(qs<HTMLInputElement>("#max-depth").value || 4),
    concurrency: Number(qs<HTMLInputElement>("#concurrency").value || 8)
  };
}

function getSelectedProfile(): Profile | null {
  if (!state.selectedProfileId) return null;
  return state.profiles.find((profile) => profile.id === state.selectedProfileId) ?? null;
}

function renderProfileSelect(): void {
  const select = qs<HTMLSelectElement>("#profile-select");
  const options = [
    `<option value="">${state.profiles.length === 0 ? "No profiles saved" : "Select profile"}</option>`,
    ...state.profiles.map(
      (profile) =>
        `<option value="${profile.id}">${profile.name} (id ${profile.id})</option>`
    )
  ];

  select.innerHTML = options.join("");
  select.value = state.selectedProfileId ? String(state.selectedProfileId) : "";
}

async function loadProfiles(projectId: number, preferredProfileId?: number): Promise<void> {
  state.profiles = await invoke<Profile[]>("list_profiles", { projectId });

  if (state.profiles.length === 0) {
    state.selectedProfileId = null;
    renderProfileSelect();
    setProfileForm();
    return;
  }

  const fallbackId = state.profiles[0].id;
  const targetId = preferredProfileId && state.profiles.some((p) => p.id === preferredProfileId)
    ? preferredProfileId
    : state.selectedProfileId && state.profiles.some((p) => p.id === state.selectedProfileId)
      ? state.selectedProfileId
      : fallbackId;

  state.selectedProfileId = targetId;
  renderProfileSelect();
  setProfileForm(getSelectedProfile() ?? undefined);
}

async function loadProjects(): Promise<void> {
  state.projects = await invoke<Project[]>("list_projects");
  const body = qs("#projects-body");

  body.innerHTML = state.projects
    .map(
      (project) => `<tr>
        <td>${project.id}</td>
        <td>${project.name}</td>
        <td>${new Date(project.updated_at).toLocaleString()}</td>
        <td><button data-project-id="${project.id}" class="select-project" type="button">Select</button></td>
      </tr>`
    )
    .join("");

  document.querySelectorAll<HTMLButtonElement>(".select-project").forEach((button) => {
    button.onclick = async () => {
      const projectId = Number(button.dataset.projectId);
      state.selectedProjectId = projectId;
      state.activeRun = null;
      state.runStatus = null;
      qs("#profile-project-info").textContent = `Selected project #${projectId}. Configure or select a profile below.`;
      await loadProfiles(projectId);
      setStatus(`Project #${projectId} selected.`);
      switchTab("profile");
    };
  });
}

async function saveNewProfile(): Promise<void> {
  if (!state.selectedProjectId) {
    setStatus("Select a project before saving a profile.");
    return;
  }

  const payload = buildProfileInput();
  if (!payload.name || !payload.start_url) {
    setStatus("Profile name and start URL are required.");
    return;
  }

  const profile = await invoke<Profile>("create_profile", {
    projectId: state.selectedProjectId,
    profileInput: payload
  });

  await loadProfiles(state.selectedProjectId, profile.id);
  setStatus(`Saved new profile: ${profile.name} (#${profile.id}).`);
}

async function updateSelectedProfile(): Promise<void> {
  if (!state.selectedProfileId) {
    setStatus("Select an existing profile before updating.");
    return;
  }

  const payload = buildProfileInput();
  if (!payload.name || !payload.start_url) {
    setStatus("Profile name and start URL are required.");
    return;
  }

  const updated = await invoke<Profile>("update_profile", {
    profileId: state.selectedProfileId,
    profileInput: payload
  });

  if (state.selectedProjectId) {
    await loadProfiles(state.selectedProjectId, updated.id);
  }
  setStatus(`Updated profile: ${updated.name} (#${updated.id}).`);
}

async function startRun(): Promise<void> {
  if (!state.selectedProjectId || !state.selectedProfileId) {
    setStatus("Select a project and profile before starting a run.");
    return;
  }

  state.activeRun = await invoke<Run>("start_run", {
    projectId: state.selectedProjectId,
    profileId: state.selectedProfileId
  });

  const selectedProfile = getSelectedProfile();
  setStatus(
    `Run #${state.activeRun.id} started using profile ${selectedProfile?.name ?? state.selectedProfileId}.`
  );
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
  } catch (error) {
    console.error(error);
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
      (page) => `<tr>
      <td>${page.id}</td>
      <td>${page.status_code ?? "-"}</td>
      <td title="${page.url_normalized}">${page.url_normalized}</td>
      <td>${page.title ?? ""}</td>
      <td>${page.h1 ?? ""}</td>
      <td>${page.word_count}</td>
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
      (issue) => `<tr>
      <td>${issue.id}</td>
      <td>${issue.page_id}</td>
      <td>${issue.severity}</td>
      <td>${issue.code}</td>
      <td>${issue.message}</td>
    </tr>`
    )
    .join("");
}

async function exportCsv(exportType: ExportType): Promise<void> {
  if (!state.activeRun) {
    setStatus("Run a crawl before exporting.");
    return;
  }

  const destinationPath = qs<HTMLInputElement>("#export-path").value.trim();
  if (!destinationPath) {
    setStatus("Set an export file path first.");
    return;
  }

  const result = await invoke<{ path: string; rows: number }>("export_csv", {
    runId: state.activeRun.id,
    exportType,
    destinationPath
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
    setStatus(`Project "${name}" created.`);
  });

  qs("#profile-select").addEventListener("change", () => {
    const selectedRaw = qs<HTMLSelectElement>("#profile-select").value;
    state.selectedProfileId = selectedRaw ? Number(selectedRaw) : null;
    const profile = getSelectedProfile();
    setProfileForm(profile ?? undefined);

    if (profile) {
      setStatus(`Selected profile ${profile.name} (#${profile.id}).`);
    }
  });

  qs("#refresh-profiles").addEventListener("click", () => {
    if (!state.selectedProjectId) {
      setStatus("Select a project before refreshing profiles.");
      return;
    }
    void loadProfiles(state.selectedProjectId);
  });

  qs("#clear-profile-form").addEventListener("click", () => {
    state.selectedProfileId = null;
    renderProfileSelect();
    setProfileForm();
    setStatus("Profile form reset. Save to create a new profile.");
  });

  qs("#save-new-profile").addEventListener("click", () => {
    void saveNewProfile();
  });

  qs("#update-profile").addEventListener("click", () => {
    void updateSelectedProfile();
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
