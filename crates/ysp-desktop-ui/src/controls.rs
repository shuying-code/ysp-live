const ACTIONS_TEMPLATE: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root {
  color-scheme: dark;
  --line: rgba(255,255,255,.12);
  --text: #edf5ff;
  --muted: #9aaaba;
}
* { box-sizing: border-box; }
html, body {
  margin: 0; width: 100%; height: 100%; overflow: hidden;
  background: transparent; color: var(--text);
  font-family: "Microsoft YaHei UI", "Segoe UI", sans-serif;
  user-select: none;
}
.bar {
  height: 100%; display: flex; align-items: center; gap: 10px;
  padding: 0 10px 0 14px;
  background: linear-gradient(180deg, rgba(26,34,46,.98), rgba(13,18,25,.98));
  border: 1px solid var(--line); border-radius: 12px;
}
.brand {
  flex: 0 0 auto; color: #8fc4ff; font-size: 11px; font-weight: 700;
  letter-spacing: .8px;
}
.channel {
  flex: 1; min-width: 76px; overflow: hidden; text-overflow: ellipsis;
  white-space: nowrap; color: var(--muted); font-size: 13px;
}
.actions { flex: 0 0 auto; display: flex; align-items: center; gap: 4px; }
.btn {
  height: 38px; min-width: 62px; padding: 0 10px;
  display: inline-flex; align-items: center; justify-content: center; gap: 5px;
  border: 1px solid transparent; border-radius: 8px;
  background: transparent; color: #d4e0ed; font: inherit; font-size: 12px;
  cursor: pointer; white-space: nowrap;
}
.btn .icon { font-size: 15px; line-height: 1; }
.btn:hover { background: rgba(255,255,255,.085); color: #fff; }
.btn.active { border-color: rgba(47,140,255,.45); background: rgba(47,140,255,.16); color: #d9ecff; }
.btn.exit:hover { background: rgba(255,93,93,.17); color: #fff; }
</style>
</head>
<body>
<div class="bar">
  <div class="brand">YSP LIVE</div>
  <div class="channel" id="channel">直播</div>
  <div class="actions">
    <button class="btn" id="windowButton" title="缩小为窗口">
      <span class="icon">▭</span><span>缩小</span>
    </button>
    <button class="btn" id="fullscreenButton" title="进入全屏">
      <span class="icon">⛶</span><span>全屏</span>
    </button>
    <button class="btn exit" id="exitButton" title="退出 YSP Live">
      <span class="icon">×</span><span>退出</span>
    </button>
  </div>
</div>
<script>
const channelNode = document.getElementById("channel");
const windowButton = document.getElementById("windowButton");
const fullscreenButton = document.getElementById("fullscreenButton");
let lastActivity = 0;

function post(message) {
  try { window.ipc.postMessage(JSON.stringify(message)); } catch (_) {}
}

function activity() {
  const now = Date.now();
  if (now - lastActivity < 500) return;
  lastActivity = now;
  post({ type: "activity" });
}

window.yspSetActions = function(fullscreen, channelName) {
  channelNode.textContent = channelName || "直播";
  windowButton.classList.toggle("active", !fullscreen);
  fullscreenButton.classList.toggle("active", !!fullscreen);
};

windowButton.addEventListener("click", () => post({ type: "windowed" }));
fullscreenButton.addEventListener("click", () => post({ type: "fullscreen" }));
document.getElementById("exitButton").addEventListener("click", () => post({ type: "exit" }));
document.addEventListener("mousemove", activity, { passive: true });
document.addEventListener("mousedown", activity, { passive: true });
document.addEventListener("wheel", activity, { passive: true });
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") post({ type: "close" });
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "q") {
    post({ type: "exit" });
  }
});
</script>
</body>
</html>
"#; // 执行语句

const QUALITY_TEMPLATE: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root {
  color-scheme: dark;
  --line: rgba(255,255,255,.12);
  --text: #edf5ff;
  --muted: #9aaaba;
}
* { box-sizing: border-box; }
html, body {
  margin: 0; width: 100%; height: 100%; overflow: hidden;
  background: transparent; color: var(--text);
  font-family: "Microsoft YaHei UI", "Segoe UI", sans-serif;
  user-select: none;
}
.quality-bar {
  height: 100%; display: flex; align-items: center; justify-content: flex-end; gap: 12px;
  padding: 0 12px 0 16px;
  background: linear-gradient(180deg, rgba(26,34,46,.98), rgba(13,18,25,.98));
  border: 1px solid var(--line); border-radius: 12px;
}
.label {
  flex: 0 0 auto; color: #8fc4ff; font-size: 12px; font-weight: 700;
  letter-spacing: .5px;
}
.options { display: flex; align-items: center; justify-content: flex-end; gap: 6px; min-width: 0; }
.quality-option {
  height: 38px; padding: 0 12px;
  display: inline-flex; align-items: center; justify-content: center; gap: 5px;
  border: 1px solid var(--line); border-radius: 8px;
  background: rgba(255,255,255,.04); color: #d4e0ed;
  font: inherit; font-size: 12px; cursor: pointer; white-space: nowrap;
}
.quality-option:hover { background: rgba(255,255,255,.105); color: #fff; }
.quality-option.active {
  border-color: rgba(47,140,255,.8); background: rgba(47,140,255,.22);
  color: #fff; font-weight: 700;
}
.quality-option:disabled { cursor: default; opacity: .62; }
.busy .quality-option.active { border-color: rgba(47,140,255,.95); }
.check { color: #8fc4ff; font-size: 11px; }
.empty { color: var(--muted); font-size: 12px; padding-right: 4px; }
</style>
</head>
<body>
<div class="quality-bar" id="qualityBar">
  <span class="label">清晰度</span>
  <div class="options" id="qualityOptions"><span class="empty">等待播放…</span></div>
</div>
<script>
const qualityBar = document.getElementById("qualityBar");
const qualityOptions = document.getElementById("qualityOptions");
let lastActivity = 0;

function post(message) {
  try { window.ipc.postMessage(JSON.stringify(message)); } catch (_) {}
}

function activity() {
  const now = Date.now();
  if (now - lastActivity < 500) return;
  lastActivity = now;
  post({ type: "activity" });
}

window.yspSetQuality = function(options, current, busy) {
  const items = Array.isArray(options) ? options : [];
  qualityBar.classList.toggle("busy", !!busy);
  qualityOptions.replaceChildren();
  if (!items.length) {
    const empty = document.createElement("span");
    empty.className = "empty";
    empty.textContent = "等待播放…";
    qualityOptions.appendChild(empty);
    return;
  }
  items.forEach((item, index) => {
    const button = document.createElement("button");
    button.className = "quality-option" + (index === current ? " active" : "");
    button.type = "button";
    button.dataset.definition = item.definition;
    button.disabled = !!busy;
    button.textContent = item.label;
    button.title = `切换到${item.label}`;
    if (index === current) {
      const check = document.createElement("span");
      check.className = "check";
      check.textContent = "✓";
      button.appendChild(check);
    }
    qualityOptions.appendChild(button);
  });
};

qualityOptions.addEventListener("click", (event) => {
  const button = event.target.closest("button[data-definition]");
  if (!button || button.disabled) return;
  post({ type: "quality", definition: button.dataset.definition });
});
document.addEventListener("mousemove", activity, { passive: true });
document.addEventListener("mousedown", activity, { passive: true });
document.addEventListener("wheel", activity, { passive: true });
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") post({ type: "close" });
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "q") {
    post({ type: "exit" });
  }
});
</script>
</body>
</html>
"#; // 执行语句

#[derive(Debug)] // 派生常用特征实现
pub enum ControlsMessage { // 定义枚举 ControlsMessage
    Quality(String), // 调用 Quality
    Windowed, // 构造或分支 Windowed
    Fullscreen, // 构造或分支 Fullscreen
    Exit, // 构造或分支 Exit
    Activity, // 构造或分支 Activity
    Close, // 构造或分支 Close
} // 结束代码块

impl ControlsMessage { // 实现方法或特征
    pub fn parse(raw: &str) -> Option<Self> { // 定义公开函数 parse
        let value: serde_json::Value = serde_json::from_str(raw).ok()?; // 绑定变量 value
        match value.get("type")?.as_str()? { // 模式匹配分支
            "quality" => Some(Self::Quality( // 匹配分支处理
                value.get("definition")?.as_str()?.to_string(), // 执行语句
            )), // 执行语句
            "windowed" => Some(Self::Windowed), // 匹配分支处理
            "fullscreen" => Some(Self::Fullscreen), // 匹配分支处理
            "exit" => Some(Self::Exit), // 匹配分支处理
            "activity" => Some(Self::Activity), // 匹配分支处理
            "close" => Some(Self::Close), // 匹配分支处理
            _ => None, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn build_actions_html() -> &'static str { // 定义公开函数 build_actions_html
    ACTIONS_TEMPLATE // 执行语句
} // 结束代码块

pub fn build_quality_html() -> &'static str { // 定义公开函数 build_quality_html
    QUALITY_TEMPLATE // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_control_messages() { // 定义函数 parses_control_messages
        assert!(matches!( // 断言校验结果
            ControlsMessage::parse(r#"{"type":"quality","definition":"fhd"}"#), // 执行语句
            Some(ControlsMessage::Quality(value)) if value == "fhd" // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            ControlsMessage::parse(r#"{"type":"windowed"}"#), // 执行语句
            Some(ControlsMessage::Windowed) // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            ControlsMessage::parse(r#"{"type":"fullscreen"}"#), // 执行语句
            Some(ControlsMessage::Fullscreen) // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            ControlsMessage::parse(r#"{"type":"exit"}"#), // 执行语句
            Some(ControlsMessage::Exit) // 构造有值选项
        )); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn html_has_quality_and_window_controls() { // 定义函数 html_has_quality_and_window_controls
        let actions = build_actions_html(); // 绑定变量 actions
        assert!(actions.contains("缩小")); // 断言校验结果
        assert!(actions.contains("全屏")); // 断言校验结果
        assert!(actions.contains("退出")); // 断言校验结果
        assert!(!actions.contains("qualityOptions")); // 断言校验结果

        let quality = build_quality_html(); // 绑定变量 quality
        assert!(quality.contains("qualityOptions")); // 断言校验结果
        assert!(quality.contains("清晰度")); // 断言校验结果
        assert!(quality.contains("quality-option")); // 断言校验结果
    } // 结束代码块
} // 结束代码块
