(() => {
  "use strict";
  const $ = id => document.getElementById(id);
  const live = document.documentElement.dataset.live === "true";
  const drawer = $("drawer");
  let workspace = JSON.parse($("snapshot").textContent);
  let data = workspace, example = null, returnTo = null;
  const language = new URL(location.href).searchParams.get("lang");
  let zh = language ? language === "zh" : document.documentElement.lang.startsWith("zh");
  let imported = false;
  let project = null, path = null, filter = "all", query = "", view = "list";
  const hasAel = p => p.ael_reports?.length || p.ael_issues?.length;
  if (new URL(location.href).searchParams.get("view") === "ael" ||
      document.documentElement.dataset.view === "ael" ||
      (!data.roadmap && !data.projects.some(p => p.groups.length) && data.projects.some(hasAel))) view = "ael";
  let detail = null, disconnected = false, busy = false, queued = false;
  const collapsed = new Set();
  const t = (en, cn) => zh ? cn : en;
  const kinds = ["todo", "active", "attention", "complete"];
  const stage = status => {
    if (status === "todo") return "planned";
    if (["in_progress","blocked","fail","attention"].includes(status)) return "developing";
    if (["pass","reviewed","accepted","delivered"].includes(status)) return "approved";
    return "awaiting";
  };
  const category = status => {
    if (["done", "pass", "reviewed", "accepted", "delivered"].includes(status)) return "complete";
    if (["todo", "pending", "review"].includes(status)) return "todo";
    if (status === "in_progress") return "active";
    return "attention";
  };
  const labels = () => ({
    delivered:t("Delivered","已交付"), phase:t("Phase","交付阶段"),
    planned: t("To develop","待开发"), developing:t("In development","开发中"),
    awaiting:t("Awaiting acceptance","待验收"), approved:t("Accepted","已通过"),
    review:t("Ready for review","待验收"), accepted:t("Accepted externally","外部确认"),
    all: t("All tasks", "全部任务"), open: t("Open", "未完成"),
    todo: t("To do", "待处理"), active: t("In progress", "进行中"),
    attention: t("Needs attention", "需关注"), complete: t("Completed", "已完成"),
    blocked: t("Blocked", "受阻"), done: t("Checklist done", "清单完成"),
    in_progress: t("In progress", "进行中"), pass: t("Test passed", "测试通过"),
    reviewed: t("Reviewed", "人工确认"), fail: t("Test failed", "测试失败"),
    stale: t("Stale evidence", "证据过期"), skip: t("Not run", "未执行"),
    uncertain: t("Inconclusive", "无法判定"), pending: t("Untested", "待验证"),
    manual: t("Needs review", "待人工确认"), milestone: t("Milestone", "里程碑"),
    markdown: t("Markdown checklist", "Markdown 清单"), json: t("JSON task list", "JSON 清单")
  });
  const statusLabel = row => data.roadmap && row.status === "todo" ? labels().planned : labels()[row.status === "pending" && !row.item.key ? "manual" : row.status];
  const icons = {
    all: "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
    folder: "M3 19V5a1 1 0 0 1 1-1h6l2 3h8a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z",
    milestone: "M5 21V4m0 1c6-5 9 4 15-1v10c-6 5-9-4-15 1",
    markdown: "M6 3h9l4 4v14H5V3z M14 3v5h5 M9 12h6 M9 16h4",
    json: "M8 3H7a2 2 0 0 0-2 2v4l-2 3 2 3v4a2 2 0 0 0 2 2h1 M16 3h1a2 2 0 0 1 2 2v4l2 3-2 3v4a2 2 0 0 1-2 2h-1",
    panel: "M3 4h18v16H3z M9 4v16",
    right: "m9 6 6 6-6 6", down: "m6 9 6 6 6-6",
    close: "M6 6l12 12M18 6 6 18",
    help: "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M9 9a3 3 0 1 1 4 3l-1 1v1 M12 17h.01",
    upload: "M12 15V3m-5 5 5-5 5 5 M4 16v4h16v-4",
    download: "M12 3v12m-5-5 5 5 5-5 M4 16v4h16v-4",
    refresh: "M20 5v5h-5 M4 19v-5h5 M20 10A8.5 8.5 0 0 0 5 7 M4 14a8.5 8.5 0 0 0 15 3",
    search: "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0 M16 16l5 5",
    list: "M8 5h13M8 12h13M8 19h13M3 5h.1M3 12h.1M3 19h.1",
    evidence: "M8 4H4v17h16V4h-4 M8 2h8v5H8z M8 14l3 3 5-6",
    architecture: "M9 2h6v5H9z M3 16h6v6H3z M15 16h6v6h-6z M12 7v5H6v4 M12 12h6v4",
    ael: "M12 2 3 6v6c0 5 6 9 9 10 3-1 9-5 9-10V6z M8 12l3 3 5-6",
    board: "M3 4h5v16H3z M10 4h5v11h-5z M17 4h4v14h-4z",
    todo: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0",
    active: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M12 7a5 5 0 0 1 0 10Z",
    attention: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M12 8v5m0 3v.1",
    complete: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M8 12l3 3 5-6",
    copy: "M9 9h12v12H9z M15 5V3H3v12h2",
    time: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0 M12 7v5l3 2"
  };
  // All project data goes through text nodes. Only constant SVG paths are drawn.
  function el(tag, cls, ...children) {
    const node = document.createElement(tag);
    node.className = cls;
    node.append(...children.filter(x => x != null));
    return node;
  }
  const span = (cls, ...children) => el("span", cls, ...children);
  function svg(tag, attrs) {
    const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
    return node;
  }
  function icon(name) {
    const node = svg("svg", {viewBox:"0 0 24 24", "aria-hidden":"true", class:"icon i-" + name});
    node.append(svg("path", {d: icons[name]}));
    return node;
  }
  function button(cls, label, action, ...children) {
    const b = el("button", cls, ...children);
    b.type = "button";
    b.title = label;
    b.setAttribute("aria-label", label);
    b.onclick = action;
    return b;
  }
  function toggle(cls, active, label, action, ...children) {
    const b = button(cls, label, action, ...children);
    b.setAttribute("aria-pressed", String(active));
    return b;
  }
  function roadmapGroups(plan) {
    return plan.phases.map(phase => {
      const group = {...phase, title: phase.id + " · " + phase.title, path: phase.id, kind:"phase"};
      const rows = phase.items.map(item => ({
        group, index:0, item, id:"task:" + item.id, status:item.status, category:category(item.status)
      }));
      return {group, key:phase.id, index:0, rows};
    });
  }
  function indexed(snapshot = data) {
    if (snapshot.roadmap) return roadmapGroups(snapshot.roadmap);
    const projects = snapshot.projects;
    return projects.flatMap((p, index) => p.groups.map(group => {
      const key = JSON.stringify([example, index, group.path]);
      const rows = group.items.map((item, n) => {
        const status = item.verdict || item.status;
        const id = JSON.stringify([key, item.key || item.id || item.text, item.key || item.id ? null : n]);
        return {id, item, group, index, status, category:category(status)};
      });
      return {key, index, group, rows};
    }));
  }
  let groups = indexed();
  const flat = list => list.flatMap(g => g.rows);
  const scope = () => groups.filter(g => (project == null || g.index === project) && (!path || path === g.group.path));
  function counts(rows) {
    const result = {all:rows.length, todo:0, active:0, attention:0, complete:0, pass:0, reviewed:0, done:0, accepted:0, delivered:0};
    for (const row of rows) {
      result[row.category]++;
      if (row.category === "complete") result[row.status]++;
    }
    result.open = result.all - result.complete;
    return result;
  }

  // A sample is its own scope. All five views and the export use the same
  // selection, while refresh still reads the live workspace behind it.
  function selectData(name) {
    const sample = workspace.examples?.find(p => p.name === name);
    example = sample?.name ?? null;
    data = sample ? {schema:workspace.schema, updated_at:workspace.updated_at, projects:[sample]} : workspace;
    groups = indexed();
  }
  function switchExample(name) {
    if (example == null) returnTo = {project,path,filter,query,view};
    selectData(name);
    if (example == null) {
      ({project,path,filter,query,view} = returnTo);
      returnTo = null;
    } else {
      const p = data.projects[0];
      view = !p.groups.length && hasAel(p) ? "ael" : "list";
      project = 0;
      path = null;
      filter = "all";
      query = "";
    }
    document.body.classList.remove("menu-open");
    render();
    window.scrollTo(0, 0);
  }
  function choose(index = null, file = null, assurance = false) {
    if (example != null) {
      selectData(null);
      returnTo = null;
      view = "list";
    }
    project = index;
    path = file;
    if (assurance) view = "ael";
    if (!assurance && (file || data.roadmap) && view === "ael") view = "list";
    filter = "all";
    query = "";
    document.body.classList.remove("menu-open");
    render();
    window.scrollTo(0, 0);
  }
  function menu() {
    const brand = el("div", "brand", el("img", "logo"), "agent-spec");
    brand.firstChild.src = document.querySelector("link[rel=icon]").href;
    brand.firstChild.alt = "";
    brand.append(button("icon-btn mobile-close", t("Close menu","关闭菜单"), sidebarToggle, icon("close")));
    const plan = workspace.roadmap;
    const all = plan ? t("All phases","全部阶段") : t("All projects","全部项目");
    const real = example == null;
    const primary = real ? groups : indexed(workspace);
    const nav = el("nav", "nav", toggle("nav-item", real && project == null && !path && (!plan || view !== "ael"),
      all, () => choose(), icon("all"), span("clip", all), span("nav-count", flat(primary).length)),
      el("h2", "overline", plan ? t("Delivery phases","交付阶段") : t("Projects", "项目")));
    if (plan) {
      for (const {group,rows} of primary) {
        const c = counts(rows);
        nav.append(toggle("nav-item", real && path === group.id, group.title, () => choose(null,group.id),
          icon("milestone"), span("clip",group.title),span("nav-count",c.complete + "/" + c.all)));
      }
      if (workspace.projects.some(hasAel)) {
        const title = t("AEL assurance","AEL 保障");
        const n = workspace.projects.reduce((sum,p) => sum + (p.ael_reports?.length || 0),0);
        nav.append(toggle("nav-item",real && view === "ael",title,() => choose(null,null,true),
          icon("ael"),span("clip",title),span("nav-count",workspace.projects.some(p => p.ael_issues?.length) ? "!" : n)));
      }
    } else workspace.projects.forEach((p, index) => {
      const local = primary.filter(g => g.index === index);
      const selected = real && project === index;
      nav.append(toggle("nav-item project", selected && !path && view !== "ael", p.name, () => choose(index),
        icon("folder"), span("clip", p.name), span("nav-count", flat(local).length)));
      for (const {group,rows} of local) {
        const {complete, all} = counts(rows);
        const entry = toggle("nav-item nested", selected && path === group.path, group.title,
          () => choose(index, group.path), icon(group.kind), span("clip", group.title), span("nav-count", complete + "/" + all));
        entry.title = group.path;
        nav.append(entry);
      }
      if (hasAel(p)) {
        const title = t("AEL assurance","AEL 保障");
        nav.append(toggle("nav-item nested", selected && view === "ael", p.name + " · " + title,
          () => choose(index,null,true), icon("ael"), span("clip",title),
          span("nav-count",p.ael_issues?.length ? "!" : p.ael_reports.length)));
      }
    });
    if (workspace.examples?.length) {
      nav.append(el("h2","overline",t("Examples","示例")));
      for (const p of workspace.examples) {
        const tasks = p.groups.reduce((n,g) => n + g.items.length,0);
        const n = p.ael_reports.length;
        const count = tasks ? t(tasks + (tasks === 1 ? " task" : " tasks"),tasks + " 项任务")
          : t(n + (n === 1 ? " report" : " reports"),n + " 份报告");
        nav.append(toggle("nav-item example",example === p.name,p.name,() => switchExample(p.name),
          icon(tasks ? "list" : "ael"),span("clip",p.name),span("nav-count",count)));
      }
    }
    const help = t("Dashboard guide","看板说明");
    return el("aside", "sidebar", brand, nav, el("div", "foot",
      button("foot-btn", help, () => show("guide"), icon("help"), help)));
  }
  function setLanguage(lang) {
    if (zh === (lang === "zh")) return;
    // Both languages match the same claims in the same order. Keep the reader's
    // place, including collapsed items that would otherwise reopen on render.
    const disclosures = () => document.querySelectorAll(".ael-report details");
    const open = Array.from(disclosures(), section => section.open);
    zh = lang === "zh";
    if (imported) data.projects[0].name = t("Local files","本地文件");
    render();
    disclosures().forEach((section,i) => { section.open = open[i]; });
    document.querySelector('.top [data-lang="'+lang+'"]').focus({preventScroll:true});
  }
  function languageSwitch() {
    const group = el("div","language");
    group.setAttribute("role","group");
    group.setAttribute("aria-label",t("Language","语言"));
    for (const [lang, label, title] of [["zh","中文","简体中文"],["en","EN","English"]]) {
      const b = toggle("",zh === (lang === "zh"),title,() => setLanguage(lang),label);
      b.dataset.lang = lang;
      b.lang = lang === "zh" ? "zh-CN" : "en";
      group.append(b);
    }
    return group;
  }
  function sidebarToggle() {
    document.body.classList.toggle(matchMedia("(max-width: 820px)").matches ? "menu-open" : "menu-closed");
  }
  function stamp() {
    const d = new Date(data.updated_at * 1000);
    const locale = zh ? "zh-CN" : "en-GB";
    const clock = d.toLocaleTimeString(locale, {hour12:false});
    if (document.documentElement.dataset.demo && !imported) {
      const demo = span("stamp demo", icon("list"),t("Sample project","示例项目"));
      demo.id = "stamp";
      return demo;
    }
    const badge = span("stamp" + (live ? disconnected ? " offline" : " live" : ""),
      live ? span("pulse") : icon("time"),
      span("", live ? disconnected ? t("Disconnected","已断开") : t("Live","实时更新") : t("Snapshot","离线快照")),
      span("when", live ? clock : d.toLocaleDateString(locale) + " " + clock));
    badge.title = d.toLocaleString(locale);
    badge.id = "stamp";
    return badge;
  }
  function header() {
    const location = data.roadmap ? data.projects[0].name : project == null ? t("All projects","全部项目") : data.projects[project].name;
    const bar = el("header", "top", button("icon-btn", t("Toggle sidebar","切换侧栏"), sidebarToggle, icon("panel")),
      span("divider"), span("crumb", example == null ? t("Workspace","工作区") : t("Example","示例")), icon("right"), span("clip", location),
      span("flex"), stamp(), languageSwitch());
    if (live) {
      const b = button("icon-btn", t("Refresh","立即刷新"), refresh, icon("refresh"));
      b.id = "refresh";
      bar.append(b);
    } else {
      const open = t("Open files","打开文件");
      const input = el("input", "");
      input.type = "file";
      input.accept = ".md,.json";
      input.multiple = true;
      input.hidden = true;
      input.onchange = () => openFiles([...input.files]);
      const chooseFiles = button(imported ? "import" : "export", open, () => input.click(), icon("upload"), span("",open));
      chooseFiles.title = t("Open lists or AEL reports in this tab", "在当前页面打开清单或 AEL 报告");
      bar.append(chooseFiles, input);
    }
    if (live || imported) {
      const save = t("Export snapshot","导出快照");
      const saveButton = button("export", save, download, icon("download"), span("",save));
      saveButton.title = data.roadmap
        ? t("Export all phases, source projects and reports","导出所有阶段、来源项目和报告")
        : t("Export the selection with all reports and hidden rows. A single list excludes reports.",
        "导出所选项目的全部报告和任务，包含筛选隐藏的行。单独导出清单时排除报告。");
      bar.append(saveButton);
    }
    return bar;
  }

  function ring(c, partial) {
    const chart = svg("svg", {viewBox:"0 0 100 100", "aria-hidden":"true"});
    let start = 0;
    const parts = ["complete", "active", "attention", "todo"].filter(k => c[k]);
    for (const key of parts.length ? parts : ["todo"]) {
      const width = c.all ? c[key] / c.all * 100 : 100;
      const gap = parts.length > 1 ? Math.min(width * 0.2, 0.9) : 0;
      chart.append(svg("circle", {
        cx:50, cy:50, r:43, fill:"none", class:key, pathLength:100,
        "stroke-dasharray":(width - gap) + " " + (100 - width + gap),
        "stroke-dashoffset":-start, "stroke-width":10
      }));
      start += width;
    }
    const percent = c.all && !partial ? Math.floor(100 * c.complete / c.all) + "%" : "—";
    return span("ring", chart, span("", percent));
  }
  function setFilter(key) {
    filter = filter === key ? "all" : key;
    if (view === "architecture") { view = "list"; render(); }
    else results();
  }
  function summary(c, partial) {
    const main = el("div", "summary", el("div", "completion", ring(c, partial),
      el("div", "totals", span("muted", partial ? t("Readable tasks", "已读取的任务") : t("Overall progress","总进度")),
        span("fraction", el("strong", "", c.complete), span("muted", " / " + c.all), span("unit", t(" done"," 项已完成"))))));
    const stats = el("div", "stats");
    for (const key of ["complete", "active", "todo", "attention"]) {
      const label = labels()[key];
      const b = toggle("metric " + key, filter === key, label, () => setFilter(key),
        span("metric-label", icon(key), label), el("strong","",c[key]));
      b.dataset.filter = key;
      stats.append(b);
    }
    main.append(stats);
    return main;
  }
  function switchView(name) {
    view = name;
    path = null;
    filter = "all";
    query = "";
    render();
  }
  function toolbar() {
    const input = el("input", "search-box");
    input.type = "search";
    input.id = "query";
    input.placeholder = view === "ael" ? t("Search rules or IDs","搜索规则或标识") : t("Search tasks or files","搜索任务或文件");
    input.setAttribute("aria-label", input.placeholder);
    input.value = query;
    input.oninput = () => { query = input.value; results(); };
    const search = el("label", "search", icon("search"), input, el("kbd", "", "/"));
    const tabs = el("div", "tabs");
    const views = {list:t("List","列表"),board:t("Board","看板"),evidence:t("Evidence","验收证据"),
      architecture:t("Architecture","架构"),ael:t("AEL assurance","AEL 保障")};
    for (const [name,title] of Object.entries(views)) {
      tabs.append(toggle("tab", view === name, title, () => {
        if (name === "ael" || view === "ael") {
          switchView(name);
          return;
        }
        view = name;
        if (view === "architecture" && !data.roadmap) { query = input.value = ""; filter = "all"; }
        for (const tab of tabs.children) tab.setAttribute("aria-pressed", String(tab.title === title));
        results();
      }, icon(name), span("", title)));
    }
    const opts = el("select", "select");
    opts.id = "filter";
    opts.setAttribute("aria-label",view === "ael" ? t("Filter claims","筛选主张") : t("Filter tasks","筛选任务"));
    const bar = el("div", "toolbar", tabs, span("flex"), search, opts);
    opts.onchange = () => { filter = opts.value; results(); };
    return bar;
  }
  function matches(row) {
    if (filter !== "all" && !(filter === "open" && row.category !== "complete")
        && filter !== row.category && filter !== row.status) return false;
    if (!query.trim()) return true;
    const {item,group,index} = row;
    return [item.text, item.key, item.id, item.test, item.source, item.detail, item.section,
      group.title, group.path, data.projects[index].name, statusLabel(row)]
      .some(s => s && s.toLowerCase().includes(query.trim().toLowerCase()));
  }
  const badge = row => span("badge " + row.category, statusLabel(row));
  function task(row, card) {
    const {item, group, index} = row;
    const b = button("task " + (card ? "card" : "line"), item.text + " · " + statusLabel(row),
      () => show(row.id));
    const key = item.key || item.id || item.section;
    const title = span("task-title", item.text);
    if (card) {
      b.append(span("card-source", icon(data.roadmap ? "milestone" : group.kind), span("clip", (data.projects.length > 1 ? data.projects[index].name + " / " : "") + group.title)),
        title, span("card-foot", badge(row), span("code clip", key || "")));
    } else {
      b.append(span("state " + row.category, icon(row.category)), title, span("key clip", key || ""),
        badge(row), icon("right"));
    }
    return b;
  }
  function listGroup({key, group, index, rows, total}) {
    const c = total;
    const state = {
      verified:[t("Verified","验收通过"),"complete"], failed:[t("Failed","验收失败"),"attention"],
      pending:[t("Pending","待验收"),"todo"], incomplete:[t("Incomplete","未完成"),"attention"],
      stale:[t("Stale","证据过期"),"attention"], unavailable:[t("Unavailable","缺少证据"),"attention"]
    }[group.state];
    const progress = el("progress","");
    progress.max = c.all;
    progress.value = c.complete;
    progress.setAttribute("aria-label", t("Completed","已完成"));
    const header = button("group-title", group.title, () => {
      if (collapsed.has(key)) collapsed.delete(key); else collapsed.add(key);
      results();
    }, icon(collapsed.has(key) ? "right" : "down"), icon(data.roadmap ? "milestone" : group.kind), span("group-name", group.title),
      data.roadmap ? span("file clip", proofCounts(group.totals)) : span("file clip", (data.projects.length > 1 ? data.projects[index].name + " / " : "") + group.path),
    span("flex"), state ? span("badge " + state[1],state[0]) : null, progress, span("group-count", c.complete + " / " + c.all));
    header.setAttribute("aria-expanded", String(!collapsed.has(key)));
    header.title = group.path;
    const box = el("section", "group", header);
    if (!collapsed.has(key)) for (const row of rows) box.append(task(row, false));
    return box;
  }
  function board(rows) {
    const columns = el("div", "board");
    const stages = {planned:"todo", developing:"active", awaiting:"review", approved:"complete"};
    for (const [name,kind] of Object.entries(stages)) {
      const entries = rows.filter(row => stage(row.status) === name);
      const column = el("section", "column " + kind, el("h3", "", icon(kind === "review" ? "time" : kind),
        labels()[name], span("column-count", entries.length)));
      column.dataset.stage = name;
      if (!entries.length) column.append(span("muted vacant", t("No tasks","暂无任务")));
      for (const row of entries) column.append(task(row, true));
      columns.append(column);
    }
    return columns;
  }
  // Show one module and its immediate neighbors. A cycle is just another link.
  const focusByGraph = new Map();
  function diagram(key, title, {nodes,edges}) {
    key = JSON.stringify([example,key]);
    const panel = el("section","diagram");
    const head = el("div","diagram-head",icon("architecture"),span("clip",title),span("flex"));
    const picker = el("select","select");
    picker.setAttribute("aria-label",t("Focus module","选择模块"));
    for (const [id,node] of nodes.entries()) {
      const opt = el("option","",node.label);
      opt.value = id;
      picker.append(opt);
    }
    head.append(picker);
    const canvas = el("div","network");
    panel.append(head, canvas);
    function focus(id) {
      focusByGraph.set(key,nodes[id].label);
      picker.value = id;
      const before = edges.filter(([,to]) => to === id);
      const after = edges.filter(([from]) => from === id);
      const node = nodes[id];
      const main = el("div","current-node",icon("architecture"),el("strong","",node.label),
        node.source ? span("",node.source) : null);
      const side = (links,incoming) => {
        const lane = el("div","lane");
        const rows = el("div","neighbors");
        const wires = svg("svg",{class:"wires",viewBox:"0 0 100 100",preserveAspectRatio:"none","aria-hidden":"true"});
        if (!links.length) rows.append(span("muted vacant",t("None","无")));
        for (const [i, [from,to,type]] of links.entries()) {
          const next = incoming ? from : to;
          const label = type === "declares" ? t("Declares","声明") :
            type === "imports" ? t("Imports","导入") : type === "omitted" ? t("Omitted","省略") : t("Depends on","依赖");
          const b = button("neighbor " + type,nodes[next].label,() => focus(next),
            span("clip",nodes[next].label),span("relation",label),icon("right"));
          b.title = nodes[next].source || nodes[next].label;
          rows.append(b);
          const position = (i + 0.5)*100/links.length;
          const start = incoming ? position : 50;
          const end = incoming ? 50 : position;
          wires.append(svg("path",{d:"M0 "+start+" C50 "+start+" 50 "+end+" 100 "+end,
            class:type,"vector-effect":"non-scaling-stroke"}));
        }
        if (incoming) lane.append(rows,wires); else lane.append(wires,rows);
        return lane;
      };
      const columns = el("div","network-body",side(before,true),main,side(after,false));
      const label = el("div","network-label",span("",t("Incoming","引用方") + " · " + before.length),
        span("",t("Selected module","当前模块")),span("",t("Outgoing","依赖或声明") + " · " + after.length));
      canvas.replaceChildren(label,columns);
    }
    picker.onchange = () => focus(Number(picker.value));
    focus(Math.max(0,nodes.findIndex(n => n.label === focusByGraph.get(key))));
    return panel;
  }
  function renderArchitecture(box) {
    const charts = [];
    data.projects.forEach((p,index) => {
      if (project != null && project !== index) return;
      if (p.architecture_error) {
        charts.push(el("p","warning",icon("attention"),span("",p.name + " · " + p.architecture_error)));
      }
      if (p.architecture) charts.push(diagram(index,p.name + " · Rust",p.architecture));
      for (const group of p.groups) {
        if (!group.modules?.length || (!data.roadmap && path && path !== group.path)) continue;
        const ids = new Map(group.modules.map(({name},i) => [name,i]));
        const nodes = group.modules.map(({name}) => ({label:name}));
        const edges = group.modules.flatMap((m,i) => m.depends_on.map(name => [i,ids.get(name),"depends"]));
        charts.push(diagram(index + "/" + group.path, p.name + " / " + group.title,{nodes,edges}));
      }
    });
    if (charts.length) box.append(el("p","board-note",t(
      "Select a module to follow direct links. Rust shows declarations and explicit sibling imports. JSON shows the supplied dependencies.",
      "点击模块查看直接关系。Rust 显示模块声明和显式的同级导入，JSON 显示清单提供的依赖。")),...charts);
    else box.append(el("div","empty",icon("architecture"),el("h2","",t("No module graph","暂无模块图")),
      el("p","",t("Choose a Rust entry with --entry or supply modules in a JSON list.",
        "用 --entry 指定 Rust 入口，其他项目可在 JSON 清单中提供 modules。")),
      el("code","",'{"title":"App","tasks":[],"modules":[{"name":"Web","depends_on":["API"]},{"name":"API"}]}')));
  }
  function results() {
    if (view === "ael") {
      const projects = data.projects.filter((_, i) => project == null || i === project);
      renderAssurance({box:$("results"), select:$("filter"), projects, filter, query, t, el, span, icon});
      return;
    }
    const scoped = scope().map(g => !data.roadmap && view === "evidence" && g.group.kind !== "milestone"
      ? {...g, rows:g.rows.filter(row => row.item.test || row.item.source || row.item.detail || row.status === "accepted")} : g);
    const totals = counts(flat(scoped));
    const select = $("filter");
    const options = ["all", "open", ...kinds, "pass", "reviewed", "done", "accepted"];
    const names = labels();
    select.replaceChildren();
    for (const key of options) {
      if (["pass","reviewed","done","accepted"].includes(key) && !totals[key] && filter !== key) continue;
      const opt = el("option", "", names[key] + "  " + totals[key]);
      opt.value = key;
      select.append(opt);
    }
    select.value = filter;
    select.classList.toggle("filtered", filter !== "all");
    for (const btn of document.querySelectorAll(".metric")) {
      btn.setAttribute("aria-pressed", String(btn.dataset.filter === filter));
    }
    const visible = scoped.map(g => ({...g, total:counts(g.rows), rows:g.rows.filter(matches)})).filter(g => g.rows.length);
    const box = $("results");
    box.replaceChildren();
    select.hidden = view === "architecture";
    $("query").parentElement.hidden = view === "architecture";
    if (view === "architecture") {
      renderArchitecture(box);
      return;
    }
    const rows = flat(visible);
    if (query || filter !== "all") {
      const reset = t("Clear filters","清除筛选");
      box.append(el("div", "matches", span("", t(rows.length + " matching tasks", "匹配 " + rows.length + " 项任务")),
        button("link", reset, () => { filter = "all"; query = $("query").value = ""; results(); }, reset, icon("close"))));
    }
    if (data.roadmap && view === "evidence") {
      roadmapEvidence(box, rows);
      return;
    }
    if (view === "evidence" && !totals.all) {
      box.append(el("div","empty",icon("evidence"),el("h2","",t("No acceptance evidence yet","尚无验收依据")),
        el("p","",t("Use a milestone or include a test, source or detail in a JSON task list.",
          "读取里程碑，或在 JSON 清单中提供 test、source 或 detail。"))));
    } else if (!totals.all) {
      const failed = document.querySelector("#warnings .warning:not(#offline)");
      if (failed || data.roadmap) {
        box.append(el("div","empty",icon("attention"),el("h2","",failed
          ? t("Check the source errors above","请检查上面的来源错误")
          : t("No tasks in this phase","此阶段还没有任务"))));
      } else {
        box.append(el("div","empty",icon("list"),el("h2","",t("Start with one outcome","从一项可验收的结果开始")),
          el("p","",t("In your project, create a milestone and edit milestones/demo.md.",
            "在项目根目录创建里程碑，然后编辑 milestones/demo.md。")),
          el("code","",t("agent-spec init demo","agent-spec init demo --lang zh")),
          el("p","",t("Or add a task to tasks.md. Use --tasks FILE for another list.",
            "也可以在 tasks.md 中添加任务，或用 --tasks FILE 读取其他清单。")),
          el("code","",t("- [ ] Review the first milestone","- [ ] 评审第一个里程碑"))));
      }
    } else if (!rows.length) {
      box.append(el("div", "empty", icon("search"), el("h2","",t("No matching tasks", "没有匹配的任务"))));
    } else if (view === "list") {
      for (const group of visible) box.append(listGroup(group));
    } else if (view === "evidence") {
      const list = el("div","proofs");
      for (const row of rows) {
        const {item,group,index,status} = row;
        const label = data.projects[index].name + " / " + (group.id || group.title)
          + (item.key ? " / " + item.key : "");
        const location = [item.source,item.test].filter(Boolean).join(" → ");
        const note = item.detail && !["pending","reviewed","pass"].includes(status) ? item.detail : "";
        list.append(button("proof task",item.text,() => show(row.id),
          span("proof-head", span("clip", label),badge(row)), span("task-title",item.text),
          location ? el("code","",location) : null,
          note ? span("reason " + row.category,note) : null));
      }
      box.append(list);
    } else {
      box.append(el("div","board-note",data.roadmap ? t("Delivery requires current evidence and explicit confirmation of required checks.","交付需要有效的验收证据和必需的人工确认。标记为需关注的任务可点开查看原因。") : t("Checked tasks await acceptance. Only test passes and explicit confirmations enter Accepted.",
        "清单勾选只计入完成率。测试通过、人工确认和外部明确验收的任务进入「已通过」。")),board(rows));
    }
  }

  function proofCounts(c) {
    return t("Tests ","测试 ") + c.passed + "/" + c.evidence + " · " +
      t("Checks ","人工确认 ") + c.confirmed + "/" + c.checks;
  }
  function proofCard(proof, optional = false) {
    const machine = !!proof.milestone;
    const state = proof.verdict || proof.status;
    const label = machine ? (proof.project === "." ? data.projects[0].name : proof.project) + " · " + proof.milestone + "/" +
      (proof.key || t("Manual","人工项")) : proof.id;
    const name = machine ? (labels()[state] || state) :
      (state === "accepted" ? t("Confirmed","已确认") : labels()[state]);
    const card = el("section", "proof roadmap-proof",
      span("proof-head",span("code",label + (optional ? t(" (optional)","（可选）") : "")),
        span("badge " + category(state),name)),
      el("p","task-title",machine ? proof.text : proof.title));
    if (machine) {
      card.append(el("code","",[proof.path, proof.source, proof.test].filter(Boolean).join(" → ")));
      if (proof.detail && state !== "pass") card.append(el("p","reason " + category(state),proof.detail));
    } else card.append(el("code","",proof.source + ":" + proof.line));
    return card;
  }
  function roadmapEvidence(box, rows) {
    const plan = data.roadmap;
    const linked = (ids, table, title) => {
      if (!ids.size) return;
      const list = el("div","proofs");
      for (const id of ids) list.append(proofCard(table[id]));
      box.append(el("h3","proof-label",title + " · " + ids.size),list);
    };
    const proofs = new Set(), checks = new Set();
    for (const {item} of rows) {
      for (const key of [...item.requires,...item.optional]) proofs.add(key);
      for (const key of [...item.checks,...item.optional_checks]) checks.add(key);
      for (const issue of item.problems) box.append(el("p","warning",issue));
    }
    linked(proofs,plan.evidence,t("Acceptance evidence","验收依据"));
    linked(checks,plan.checks,t("Manual checks","人工检查"));
    if (!path && !query && filter==="all") {
      linked(new Set(plan.unlinked),plan.evidence,t("Unlinked evidence","未关联的验收依据"));
      linked(new Set(plan.unlinked_checks),plan.checks,t("Unlinked checks","未关联的人工检查"));
    }
    if (!box.querySelector(".proof,.warning")) box.append(el("p","empty",t("No linked evidence","暂无关联证据")));
  }
  function field(name, value, copy = false) {
    const block = el("section", "field", el("h3", "", name));
    if (copy) {
      const text = el("code", "", value);
      const copyButton = button("icon-btn", t("Copy","复制") + " " + name, async () => {
        try {
          await navigator.clipboard.writeText(value);
          copyButton.replaceChildren(icon("complete"));
        } catch {
          const selection = window.getSelection();
          selection.selectAllChildren(text);
          copyButton.title = t("Copy the selection","请复制选中的文字");
        }
      }, icon("copy"));
      block.append(el("div", "snippet", text, copyButton));
    } else block.append(el("p", "", value));
    return block;
  }
  function details(row) {
    const {group, item, index, status} = row;
    const location = (data.roadmap ? item.source : group.path) + (item.line ? ":" + item.line : "");
    drawer.append(badge(row), heading(item.text), el("p", "context",
      [data.projects[index].name, group.title, item.section].filter(Boolean).join(" / ")),
      field(t("Source","任务来源"), location, true));
    if (item.id) drawer.append(field(t("Task ID","任务编号"), item.id));
    if (data.roadmap) {
      drawer.append(field(t("Development status","开发状态"),statusLabel({status:item.development,item})));
      for (const reason of item.problems) drawer.append(el("p","warning",reason));
      for (const [ids,optional] of [[item.requires,false],[item.optional,true]]) {
        for (const i of ids) drawer.append(proofCard(data.roadmap.evidence[i],optional));
      }
      for (const [ids,optional] of [[item.checks,false],[item.optional_checks,true]]) {
        for (const id of ids) drawer.append(proofCard(data.roadmap.checks[id],optional));
      }
      return;
    }
    if (group.kind !== "milestone") {
      drawer.append(field(labels()[group.kind], t("This is the status from the task list. Test evidence is tracked separately.",
        "这里展示源清单记录的进展。清单完成不会计入测试通过。")));
      if (item.test) drawer.append(field(t("Reported test","外部测试"), item.test, true));
      if (item.source) drawer.append(field(t("Reported source","外部源码位置"), item.source, true));
      if (item.detail) drawer.append(field(t("Notes","备注"), item.detail));
      return;
    }
    drawer.append(field(t("Goal","里程碑目标"), group.goal));
    if (item.key) {
      drawer.append(field(t("Acceptance key","验收标识"), group.id + "/" + item.key, true));
      if (item.test) drawer.append(field(t("Test","测试"), item.test, true));
      if (item.source) drawer.append(field(t("Test file","测试文件"), item.source, true));
      if (status !== "pass") {
        if (item.detail) drawer.append(field(status === "fail" ? t("Failure reason","失败原因") : t("Evidence","验收依据"), item.detail));
        drawer.append(
          field(t("Verify in this project","在该项目目录中重新验证"), "agent-spec verify " + group.id, true));
      }
    } else {
      drawer.append(field(t("Human review","人工验收"), status === "reviewed"
        ? t("Marked as reviewed in the milestone.","已在里程碑中勾选确认。")
        : t("Ask a person to review and update the milestone.","请由人工核对后更新里程碑原文。")));
    }
    if (group.references.length) drawer.append(field(t("References","相关文档"), group.references.join("\n")));
  }
  function heading(text) {
    const title = el("h2", "", text);
    title.id = "detail-title";
    return title;
  }
  function show(id) {
    detail = id;
    const close = button("icon-btn", t("Close","关闭"), () => drawer.close(), icon("close"));
    drawer.replaceChildren(el("div", "drawer-bar", span("overline", id === "guide"
      ? "agent-spec" : t("Task details","任务详情")), close));
    if (id === "guide") {
      drawer.append(heading(t("Reading this dashboard","如何阅读看板")),
        field(t("Progress","进度计算"), data.roadmap ? t("Each task ID counts once. Tests and manual checks are counted separately. The export includes all phases and raw sources.","每个任务 ID 只计一次。测试和人工检查单独统计。快照包含所有阶段和原始来源。") : t("Each task or acceptance item counts once. Completed includes passed tests, human reviews and finished checklist tasks. Use the filter to inspect each kind.",
          "每条任务或验收项计一次。已完成包括测试通过、人工确认和清单完成，可用筛选菜单分别查看。")),
        field(t("Needs attention","需关注"), t("Blocked tasks, failures, skipped tests, inconclusive results and stale evidence remain open. A source error hides the overall percentage.",
          "受阻、测试失败、未执行、无法判定和证据过期都算未完成。读取出错时隐藏整体百分比。")),
        field(t("Task sources","任务来源"), t("Reads milestones, Markdown checklists and selected JSON lists. Use --project DIR for more projects or --tasks FILE for an extra list under --code.",
          "读取里程碑、Markdown 清单和指定的 JSON 清单。用 --project DIR 添加项目，用 --tasks FILE 添加 --code 目录内的清单。")),
        field(t("AEL assurance","AEL 保障"),t("An obligation states a rule the claim must satisfy. Use the language switch above, search for the rule or its ID, then expand the original report text to check its scope. AEL results do not change task progress.",
          "验证义务是主张必须满足的规则。用顶栏切换中英文，可按规则或标识搜索，展开「查看报告原文」核对适用范围。AEL 判定不改变任务进度。")),
        field(t("Read only","只读"), live
          ? t("Watches files and checks again every 10 seconds while visible. Edit the original files to update tasks. Exported HTML includes task text and evidence.",
            "监听文件变化，页面可见时每 10 秒再核对一次。请在源文件里更新任务。导出的 HTML 会包含任务原文与验收依据。")
          : t("This snapshot is fixed at export time. Run agent-spec status --dashboard for live updates.",
            "离线快照保留导出时的状态。运行 agent-spec status --dashboard 可查看实时进度。")));
    } else {
      const row = flat(groups).find(r => r.id === id);
      if (row) details(row);
      else drawer.append(heading(t("The source task changed. Reopen it from the list.","任务来源已变化，请从列表重新打开。")));
    }
    if (!drawer.open) drawer.showModal();
  }
  drawer.onclose = () => { detail = null; };
  drawer.onclick = event => {
    if (event.target === drawer && event.clientX < drawer.getBoundingClientRect().left) drawer.close();
  };
  function render() {
    const navScroll = document.querySelector(".nav")?.scrollTop || 0;
    const typing = document.activeElement?.id === "query";
    const cursor = typing && [$("query").selectionStart, $("query").selectionEnd];
    if (path && !scope().length) path = null;
    document.documentElement.lang = zh ? "zh-CN" : "en";
    const ael = view === "ael";
    // A link carries presentation choices only. Offline snapshots use the
    // language and view saved on their root element.
    if (location.protocol === "http:" || location.protocol === "https:") {
      const url = new URL(location.href);
      url.searchParams.set("lang",zh ? "zh" : "en");
      if ((returnTo?.view ?? view) === "ael") url.searchParams.set("view","ael");
      else url.searchParams.delete("view");
      if (url.href !== location.href) history.replaceState(history.state,"",url);
    }
    const title = ael ? t("AEL assurance","AEL 保障") : path ? scope()[0].group.title : data.roadmap ? t("Delivery overview","交付总览") : t("Project overview","项目总览");
    document.title = title + " · agent-spec";
    const scoped = scope();
    const c = counts(flat(scoped));
    const n = project == null ? data.projects.length : 1;
    const m = scoped.filter(g => g.group.kind === "milestone").length;
    const lists = scoped.length - m;
    const verified = scoped.filter(g => g.group.state === "verified").length;
    const total = [
      t(n + (n === 1 ? " project" : " projects"), n + " 个项目"),
      m ? t(verified + "/" + m + (m === 1 ? " milestone verified" : " milestones verified"),
        "里程碑通过 " + verified + "/" + m) : null,
      lists ? t(lists + (lists === 1 ? " list" : " lists"), lists + " 份清单") : null,
    ].filter(Boolean).join(" · ");
    const open = t(c.open + " open", c.open + " 项未完成");
    const planTotals = data.roadmap && (path ? scoped[0].group.totals : data.roadmap.totals);
    const reportCount = data.projects.reduce((n,p,i) =>
      n + ((project == null || project === i) ? p.ael_reports?.length || 0 : 0),0);
    const caption = ael ? t(reportCount + (reportCount === 1 ? " report" : " reports") + " · Separate from task progress",
      reportCount + " 份报告 · 独立于任务进度") :
      planTotals ? t("Delivered ","已交付 ") + planTotals.delivered + "/" + planTotals.tasks + " · " + proofCounts(planTotals) :
      path || total;
    const subtitle = span("caption",caption);
    if (!ael && !path) {
      const errors = data.projects.reduce((n,p,i) =>
        n + ((project == null || project === i) ? p.ael_issues?.length || 0 : 0),0);
      if (reportCount || errors) {
        const label = errors ? t("AEL source errors: ","AEL 来源错误 ") + errors
          : t("AEL reports: ","AEL 报告 ") + reportCount;
        subtitle.append(" · ", button("link report-count",label,() => switchView("ael"),label,icon("right")));
      }
    }
    const heading = el("div", "heading", el("h1", "", title), subtitle,
      ael ? null : button("open-count",open,() => { view = "list"; query = ""; filter = "open"; render(); },open,icon("right")));
    const main = el("main", "main");
    if (example != null) {
      const back = t("Back to workspace","返回工作区");
      main.append(el("div","example-note",icon("list"),span("",t("Example","示例")+" · "+example,
        " · ",t("Excluded from workspace totals","不计入工作区进度")),span("flex"),
        button("back-workspace",back,() => switchExample(null),back,icon("right"))));
    }
    main.append(heading);
    const warnings = el("div", "warnings");
    warnings.id = "warnings";
    let partial = false;
    data.projects.forEach((p, index) => {
      if (project != null && project !== index) return;
      for (const issue of ael ? p.ael_issues || [] : p.issues) {
        if (!data.roadmap && path && path !== issue.path) continue;
        partial = true;
        warnings.append(el("p", "warning", icon("attention"), span("",
          t("Source error","来源读取失败") + " · " + p.name + " / " + issue.path + " · " + issue.message)));
      }
    });
    const offline = el("p", "warning", icon("attention"), t("Cannot refresh. Showing the last successful read.",
      "暂时无法刷新，当前显示上次成功读取的数据。"));
    offline.id = "offline";
    offline.hidden = !disconnected;
    warnings.prepend(offline);
    const content = el("div", "results");
    content.id = "results";
    main.append(warnings);
    if (!ael) main.append(summary(c, partial));
    main.append(toolbar(), content);
    $("app").replaceChildren(menu(), button("shade", t("Close menu","关闭菜单"), sidebarToggle),
      el("div", "page", header(), main));
    results();
    document.querySelector(".nav").scrollTop = navScroll;
    if (typing) {
      $("query").focus({preventScroll:true});
      $("query").setSelectionRange(...cursor);
    }
    if (detail) show(detail);
  }
  async function openFiles(files) {
    if (!files.length) return;
    const local = {name:t("Local files","本地文件"), groups:[], issues:[], ael_reports:[], ael_issues:[]};
    const names = new Set();
    for (const file of files) {
      let report = false;
      try {
        const source = await file.text();
        const json = /\.json$/i.test(file.name) ? JSON.parse(source) : null;
        report = json && (json.assurance || json.report || json.status === "readonly_spec_blocked" || json.status === "evaluated");
        const group = report ? readAssurance(file.name, json, zh) : readChecklist(file.name, source, zh);
        let i = 1;
        while (names.has(group.path)) group.path = file.name + " (" + (++i) + ")";
        names.add(group.path);
        (report ? local.ael_reports : local.groups).push(group);
      } catch (err) {
        (report ? local.ael_issues : local.issues).push({path:file.name, message:err.message});
      }
    }
    workspace = {schema:1, updated_at:Math.floor(Date.now()/1000), projects:[local]};
    selectData(null);
    imported = true;
    collapsed.clear();
    focusByGraph.clear();
    // A plain list may have neither architecture nor evidence to display.
    view = hasAel(local) ? "ael" : "list";
    choose();
  }
  function download() {
    // Export the same application with fresh data and network access disabled.
    const root = document.documentElement.cloneNode(true);
    root.dataset.live = "false";
    root.dataset.view = view;
    if (example != null) root.dataset.demo = "true";
    else delete root.dataset.demo;
    const selected = {schema:data.schema, updated_at:data.updated_at, projects:project == null ? data.projects : [{
      ...data.projects[project], groups:scope().map(g => g.group),
      ...(path ? {ael_reports:[], ael_issues:[]} : {}),
      issues:data.projects[project].issues.filter(issue => !path || issue.path === path)
    }]};
    if (data.roadmap) selected.roadmap = data.roadmap;
    root.querySelector("body").className = "";
    root.querySelector("meta[http-equiv]").content =
      root.querySelector("meta[http-equiv]").content.replace("connect-src 'self'", "connect-src 'none'");
    root.querySelector("#app").replaceChildren();
    root.querySelector("dialog").replaceChildren();
    root.querySelector("#snapshot").textContent = JSON.stringify(selected).replaceAll("<", "\\u003c");
    const url = URL.createObjectURL(new Blob(["<!doctype html>\n", root.outerHTML], {type:"text/html"}));
    const link = el("a", "");
    link.href = url;
    link.download = "agent-spec-" + data.updated_at + ".html";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
  async function refresh() {
    if (!live || document.hidden) return;
    if (busy) { queued = true; return; }
    busy = true;
    $("refresh").classList.add("busy");
    try {
      const response = await fetch("/data.json", {cache:"no-store", signal:AbortSignal.timeout(15000)});
      if (!response.ok) throw new Error();
      const next = await response.json();
      if (next.schema !== 1 || !Array.isArray(next.projects)) throw new Error();
      disconnected = false;
      const changed = JSON.stringify(next.projects) !== JSON.stringify(workspace.projects) ||
        JSON.stringify(next.roadmap) !== JSON.stringify(workspace.roadmap) ||
        JSON.stringify(next.examples) !== JSON.stringify(workspace.examples);
      workspace = next;
      if (example != null && !next.examples?.some(p => p.name === example)) switchExample(null);
      else if (changed) { selectData(example); render(); }
      else data.updated_at = next.updated_at;
    } catch {
      disconnected = true;
    } finally {
      busy = false;
      $("refresh").classList.remove("busy");
      $("offline").hidden = !disconnected;
      $("stamp").replaceWith(stamp());
      if (queued) { queued = false; refresh(); }
    }
  }
  document.addEventListener("keydown", e => {
    if (drawer.open) return;
    if (e.key === "Escape") {
      document.body.classList.remove("menu-open");
      if (document.activeElement === $("query")) $("query").blur();
    } else if ((e.key === "/" && document.activeElement !== $("query")) ||
      ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k")) {
      e.preventDefault();
      if (view === "architecture") document.querySelector(".diagram select")?.focus();
      else $("query").select();
    }
  });
  render();
  if (live) {
    if (window.EventSource) {
      let timer;
      const events = new EventSource("/events");
      events.onerror = () => {
        disconnected = true;
        $("offline").hidden = false;
        $("stamp").replaceWith(stamp());
      };
      events.onmessage = () => {
        clearTimeout(timer);
        timer = setTimeout(refresh, 180);
      };
    }
    setInterval(refresh, 10000);
    document.addEventListener("visibilitychange", refresh);
  }
})();
