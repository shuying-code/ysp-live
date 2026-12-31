use serde::Serialize; // 引入模块 serde::Serialize
use std::time::Instant; // 引入模块 std::time::Instant
use ysp_core::ChannelCatalog; // 引入模块 ysp_core::ChannelCatalog

const DRAWER_TEMPLATE: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root { color-scheme: dark; }
* { box-sizing: border-box; }
html, body {
  margin: 0; width: 100%; height: 100%; overflow: hidden;
  background: #0b0b0b; color: #e8f2ff;
  font-family: "Microsoft YaHei UI", "Segoe UI", sans-serif;
  user-select: none;
}
body { display: flex; flex-direction: column; }
.top {
  height: 54px; flex: 0 0 auto; display: flex; align-items: center; gap: 10px;
  padding: 0 14px 0 18px; background: #0b0b0b;
  border-bottom: 1px solid rgba(255,255,255,.09);
}
.title { font-size: 17px; font-weight: 600; letter-spacing: .5px; }
.sub { flex: 1; min-width: 0; color: #9aa9b4; font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.actions { display: flex; align-items: center; gap: 4px; }
.close {
  width: 32px; height: 32px; border: 0; border-radius: 16px; cursor: pointer;
  background: transparent; color: #aebdc8; font-size: 22px; line-height: 30px;
}
.close:hover { background: rgba(255,255,255,.1); color: #fff; }
.main { flex: 1; min-height: 0; display: flex; }
.channels {
  width: 34%; min-width: 210px; max-width: 330px; overflow-y: auto;
  background: #0b0b0b; border-right: 1px solid rgba(255,255,255,.13);
  padding-bottom: 28px;
}
.group {
  position: sticky; top: 0; z-index: 1; padding: 14px 16px 7px;
  background: #0b0b0b; color: #8296a3; font-size: 12px; font-weight: 600;
}
.channel {
  height: 44px; display: flex; align-items: center; gap: 8px;
  padding: 0 16px; border-left: 3px solid transparent; cursor: pointer;
  font-size: 14px; white-space: nowrap; overflow: hidden;
}
.channel:hover { background: rgba(30,136,229,.22); }
.channel.active { background: #0d47a1; border-left-color: #42a5f5; font-weight: 600; }
.channel .name { overflow: hidden; text-overflow: ellipsis; }
.badge {
  flex: 0 0 auto; padding: 1px 5px; border: 1px solid rgba(255,193,7,.55);
  border-radius: 4px; color: #ffd54f; font-size: 10px; font-weight: 500;
}
.guide { flex: 1; min-width: 0; display: flex; flex-direction: column; background: #161616; }
.guide-head {
  flex: 0 0 auto; padding: 14px 18px 11px;
  border-bottom: 1px solid rgba(255,255,255,.08);
}
.guide-title { font-size: 15px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.guide-date { margin-top: 4px; color: #98a8b3; font-size: 12px; }
.guide-list { flex: 1; min-height: 0; overflow-y: auto; padding: 6px 0 28px; }
.program {
  padding: 9px 18px; border-left: 3px solid transparent;
  color: #dfeaf3; font-size: 13px; line-height: 1.35;
}
.program .time { color: #90caf9; margin-right: 9px; font-variant-numeric: tabular-nums; }
.program.current { background: #0d47a1; border-left-color: #90caf9; color: #fff; font-weight: 600; }
.program.current .time { color: #fff; }
.state { padding: 24px 18px; color: #98a8b3; font-size: 13px; line-height: 1.5; }
::-webkit-scrollbar { width: 8px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: rgba(255,255,255,.18); border-radius: 4px; }
::-webkit-scrollbar-thumb:hover { background: rgba(255,255,255,.28); }
</style>
</head>
<body>
<div class="top">
  <div class="title">直播频道</div>
  <div class="sub" id="currentName"></div>
  <div class="actions">
    <button class="close" id="closeButton" title="收起频道与控制 (Esc)">×</button>
  </div>
</div>
<div class="main">
  <div class="channels" id="channels"></div>
  <div class="guide">
    <div class="guide-head">
      <div class="guide-title" id="guideChannel">节目单</div>
      <div class="guide-date">__DATE_LABEL__</div>
    </div>
    <div class="guide-list" id="guideList"></div>
  </div>
</div>
<script>
const CHANNELS = __CHANNELS__;
let currentPid = __INITIAL_PID__;
let guidePid = "";
let guidePrograms = [];
let guideState = "idle";
let guideMessage = "";
let lastActivity = 0;

function post(message) {
  try { window.ipc.postMessage(JSON.stringify(message)); } catch (_) {}
}

function activity() {
  const now = Date.now();
  if (now - lastActivity < 700) return;
  lastActivity = now;
  post({ type: "activity" });
}

function escapeHtml(value) {
  return String(value == null ? "" : value)
    .replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;").replaceAll("'", "&#39;");
}

function channelByPid(pid) {
  return CHANNELS.find((channel) => channel.pid === pid) || null;
}

function currentRow() {
  return Array.from(document.querySelectorAll(".channel"))
    .find((row) => row.dataset.pid === currentPid) || null;
}

function renderChannels() {
  const groups = [];
  for (const channel of CHANNELS) {
    let group = groups.find((item) => item.kind === channel.kind);
    if (!group) { group = { kind: channel.kind, items: [] }; groups.push(group); }
    group.items.push(channel);
  }
  document.getElementById("channels").innerHTML = groups.map((group) => {
    const rows = group.items.map((channel) => {
      const badge = channel.badge
        ? `<span class="badge">${escapeHtml(channel.badge)}</span>` : "";
      return `<div class="channel" data-pid="${escapeHtml(channel.pid)}">` +
        `<span class="name">${escapeHtml(channel.name)}</span>${badge}</div>`;
    }).join("");
    return `<div class="group">${escapeHtml(group.kind)}</div>${rows}`;
  }).join("");
  document.querySelectorAll(".channel").forEach((row) => {
    row.addEventListener("click", () => selectChannel(row.dataset.pid));
  });
  updateCurrent();
  scrollToCurrent();
}

function updateCurrent() {
  const channel = channelByPid(currentPid);
  document.querySelectorAll(".channel").forEach((row) => {
    row.classList.toggle("active", row.dataset.pid === currentPid);
  });
  document.getElementById("currentName").textContent = channel ? channel.name : "直播";
  document.getElementById("guideChannel").textContent = channel
    ? `${channel.name} · 节目单` : "节目单";
}

function scrollToCurrent() {
  const row = currentRow();
  if (!row) return;
  requestAnimationFrame(() => {
    setTimeout(() => {
      const pane = document.getElementById("channels");
      const paneRect = pane.getBoundingClientRect();
      const rowRect = row.getBoundingClientRect();
      const target = pane.scrollTop + rowRect.top - paneRect.top -
        (pane.clientHeight - rowRect.height) / 2;
      pane.scrollTo(0, Math.max(0, target));
    }, 120);
  });
}

function renderGuide() {
  const list = document.getElementById("guideList");
  if (guideState === "loading") {
    list.innerHTML = `<div class="state">正在加载节目单…</div>`;
    return;
  }
  if (guideState === "error") {
    list.innerHTML = `<div class="state">节目单加载失败<br>${escapeHtml(guideMessage)}</div>`;
    return;
  }
  if (guideState === "empty") {
    list.innerHTML = `<div class="state">今天暂无节目单</div>`;
    return;
  }
  if (!guidePrograms.length) {
    list.innerHTML = `<div class="state">选择频道后显示节目单</div>`;
    return;
  }
  const now = Date.now() / 1000;
  list.innerHTML = guidePrograms.map((program) => {
    const current = now >= program.start && now < program.end;
    return `<div class="program${current ? " current" : ""}">` +
      `<span class="time">${escapeHtml(program.startLabel)}–${escapeHtml(program.endLabel)}</span>` +
      `${escapeHtml(program.title)}</div>`;
  }).join("");
  const current = list.querySelector(".program.current");
  if (current) {
    setTimeout(() => current.scrollIntoView({ block: "center" }), 30);
  }
}

function selectChannel(pid) {
  if (!pid) return;
  if (pid === currentPid) { post({ type: "activity" }); return; }
  currentPid = pid;
  guidePid = pid;
  guideState = "loading";
  guidePrograms = [];
  updateCurrent();
  renderGuide();
  post({ type: "select_channel", pid });
  scrollToCurrent();
}

window.yspSetCurrent = function(pid) {
  currentPid = pid || "";
  updateCurrent();
  scrollToCurrent();
};

window.yspSetGuide = function(pid, programs, status, message) {
  if (pid !== currentPid) return;
  guidePid = pid;
  guidePrograms = Array.isArray(programs) ? programs : [];
  guideState = status || "ready";
  guideMessage = message || "";
  renderGuide();
};

document.getElementById("closeButton").addEventListener("click", () => post({ type: "close" }));
document.addEventListener("mousemove", activity, { passive: true });
document.addEventListener("mousedown", activity, { passive: true });
document.addEventListener("wheel", activity, { passive: true });
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") post({ type: "close" });
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "q") {
    post({ type: "quit" });
  }
});

renderChannels();
renderGuide();
</script>
</body>
</html>
"#; // 执行语句

#[derive(Debug)] // 派生常用特征实现
pub enum DrawerMessage { // 定义枚举 DrawerMessage
    SelectChannel(String), // 调用 SelectChannel
    Activity, // 构造或分支 Activity
    Close, // 构造或分支 Close
    Quit, // 构造或分支 Quit
} // 结束代码块

impl DrawerMessage { // 实现方法或特征
    pub fn parse(raw: &str) -> Option<Self> { // 定义公开函数 parse
        let value: serde_json::Value = serde_json::from_str(raw).ok()?; // 绑定变量 value
        match value.get("type")?.as_str()? { // 模式匹配分支
            "select_channel" => Some(Self::SelectChannel(value.get("pid")?.as_str()?.to_string())), // 匹配分支处理
            "activity" => Some(Self::Activity), // 匹配分支处理
            "close" => Some(Self::Close), // 匹配分支处理
            "quit" => Some(Self::Quit), // 匹配分支处理
            _ => None, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub struct DrawerState { // 定义结构体 DrawerState
    pub visible: bool, // 字段/参数 visible
    pub hide_at: Option<Instant>, // 字段/参数 hide_at
    pub shown_at: Option<Instant>, // 字段/参数 shown_at
    pub scroll_at: Option<Instant>, // 字段/参数 scroll_at
    pub current_pid: Option<String>, // 字段/参数 current_pid
    pub generation: u64, // 字段/参数 generation
} // 结束代码块

impl DrawerState { // 实现方法或特征
    pub fn new(current_pid: Option<String>) -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            visible: false, // 字段/参数 visible
            hide_at: None, // 字段/参数 hide_at
            shown_at: None, // 字段/参数 shown_at
            scroll_at: None, // 字段/参数 scroll_at
            current_pid, // 传入或列举 current_pid
            generation: 0, // 字段/参数 generation
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Serialize)] // 派生常用特征实现
struct MenuChannel { // 定义结构体 MenuChannel
    name: String, // 字段/参数 name
    pid: String, // 字段/参数 pid
    kind: String, // 字段/参数 kind
    badge: Option<&'static str>, // 字段/参数 badge
} // 结束代码块

pub fn build_html( // 定义公开函数 build_html
    catalog: &ChannelCatalog, // 字段/参数 catalog
    date_label: &str, // 字段/参数 date_label
    initial_pid: Option<&str>, // 字段/参数 initial_pid
) -> anyhow::Result<String> { // 执行语句
    let channels = catalog // 绑定变量 channels
        .channels // 调用方法 channels
        .iter() // 调用方法 iter
        .filter(|channel| !channel.requires_membership()) // 按条件过滤
        .map(|channel| MenuChannel { // 映射转换值
            name: channel.name.clone(), // 字段/参数 name
            pid: channel.pid.clone(), // 字段/参数 pid
            kind: channel.kind.label().to_string(), // 字段/参数 kind
            badge: channel.badge(), // 字段/参数 badge
        }) // 结束代码块
        .collect::<Vec<_>>(); // 收集为集合
    let channels = serde_json::to_string(&channels)?; // 绑定变量 channels
    let initial_pid = serde_json::to_string(initial_pid.unwrap_or(""))?; // 绑定变量 initial_pid
    Ok(DRAWER_TEMPLATE // 返回成功结果
        .replace("__CHANNELS__", &channels) // 调用方法 replace
        .replace("__INITIAL_PID__", &initial_pid) // 调用方法 replace
        .replace("__DATE_LABEL__", date_label)) // 调用方法 replace
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_drawer_messages() { // 定义函数 parses_drawer_messages
        assert!(matches!( // 断言校验结果
            DrawerMessage::parse(r#"{"type":"select_channel","pid":"600001859"}"#), // 执行语句
            Some(DrawerMessage::SelectChannel(pid)) if pid == "600001859" // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            DrawerMessage::parse(r#"{"type":"activity"}"#), // 执行语句
            Some(DrawerMessage::Activity) // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            DrawerMessage::parse(r#"{"type":"close"}"#), // 执行语句
            Some(DrawerMessage::Close) // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            DrawerMessage::parse(r#"{"type":"quit"}"#), // 执行语句
            Some(DrawerMessage::Quit) // 构造有值选项
        )); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn html_contains_catalog_and_initial_pid() { // 定义函数 html_contains_catalog_and_initial_pid
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let html = build_html(&catalog, "11月28日 周六", Some("600152137")).unwrap(); // 绑定变量 html
        assert!(html.contains("CCTV1")); // 断言校验结果
        assert!(html.contains("600152137")); // 断言校验结果
        assert!(html.contains("11月28日 周六")); // 断言校验结果
        assert!(!html.contains("CCTV风云剧场频道")); // 断言校验结果
    } // 结束代码块
} // 结束代码块
