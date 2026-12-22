from __future__ import annotations

import asyncio
import json
import os
import re
import sys
import time
from pathlib import Path
from typing import Any

import httpx

PROJECT_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PROJECT_ROOT))

from app.mcp_manager import mcp_manager

BASE_URL = os.environ.get("MNA_BASE_URL", "http://127.0.0.1:1236").rstrip("/")
REPORT_DIR = Path(__file__).resolve().parents[2] / "data" / "qa"


def extract_tool_text(result: Any) -> str:
    if isinstance(result, dict):
        if result.get("isError"):
            raise RuntimeError(str(result))
        blocks = result.get("content", [])
        return "\n".join(str(block.get("text", "")) for block in blocks if isinstance(block, dict))
    return str(result)


def parse_evaluate_result(text: str) -> dict[str, Any]:
    start = text.find("### Result")
    if start < 0:
        raise RuntimeError(f"Browser evaluate did not return a result: {text[:1000]}")
    start = text.find("\n", start) + 1
    end = text.find("\n### Ran Playwright code", start)
    raw = text[start:end if end >= 0 else None].strip()
    return json.loads(raw)


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


async def main() -> int:
    REPORT_DIR.mkdir(parents=True, exist_ok=True)
    report: dict[str, Any] = {
        "base_url": BASE_URL,
        "started_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
        "checks": {},
    }
    browser = None
    try:
        health = httpx.get(f"{BASE_URL}/api/v1/system/health", timeout=5).json()
        require(health.get("version") == "0.2.0", "E2E target must be the 0.2.0 test build.")
        sessions = httpx.get(f"{BASE_URL}/api/sessions", timeout=5).json().get("sessions", [])
        report["existing_session_count"] = len(sessions)

        await mcp_manager.connect_server("playwright")
        browser = mcp_manager.servers["playwright"]

        async def call(name: str, arguments: dict[str, Any] | None = None) -> str:
            return extract_tool_text(await browser.call_tool(name, arguments or {}))

        await call("browser_navigate", {"url": BASE_URL + "/"})
        await call("browser_wait_for", {"time": 2})

        if sessions:
            await call(
                "browser_click",
                {
                    "target": "button[data-view='agent']",
                    "element": "Agent workspace navigation item",
                },
            )
        else:
            # Avoid creating a persistent session solely to test the UI.
            await call(
                "browser_evaluate",
                {
                    "function": "() => { document.querySelectorAll('.view').forEach(x=>x.classList.remove('active')); document.querySelector('#view-agent').classList.add('active'); state.view='agent'; refreshAgentMonitor(); return 'agent view activated without creating a session'; }",
                    "format": "string",
                },
            )

        await call("browser_wait_for", {"time": 3})
        snapshot = await call(
            "browser_snapshot",
            {"target": ".agent-layout", "depth": 4, "boxes": True},
        )
        report["checks"]["agent_view_snapshot"] = "Live agent and runtime monitor" in snapshot
        require(report["checks"]["agent_view_snapshot"], "Agent inspector is missing from the accessibility snapshot.")

        evaluate_script = r"""() => {
          const input=document.querySelector('#chatInput');
          const effort=document.querySelector('#chatEffort');
          const pane=document.querySelector('.agent-inspector');
          const before={
            viewActive:document.querySelector('#view-agent').classList.contains('active'),
            inspectorVisible:getComputedStyle(pane).display!=='none',
            inspectorWidth:pane.getBoundingClientRect().width,
            grid:getComputedStyle(document.querySelector('.agent-layout')).gridTemplateColumns,
            effortDisabled:effort.disabled,
            efforts:Array.from(effort.options).map(o=>({value:o.value,disabled:o.disabled})),
            monitorStatus:document.querySelector('#monitorStatus').textContent,
            model:document.querySelector('#monitorModel').textContent,
            context:document.querySelector('#monitorContext').textContent,
            cpu:document.querySelector('#monitorCpu').textContent,
            ram:document.querySelector('#monitorRam').textContent,
            ramFree:document.querySelector('#monitorRamFree').textContent,
            gpuMemory:document.querySelector('#monitorGpuMemory').textContent
          };
          input.value='\u0633\u0644\u0627\u0645\u060c \u0644\u0637\u0641\u0627\u064b \u0648\u0636\u0639\u06cc\u062a \u0645\u062f\u0644 \u0631\u0627 \u062a\u0648\u0636\u06cc\u062d \u0628\u062f\u0647';
          input.dispatchEvent(new Event('input',{bubbles:true}));
          const persian={dir:input.dir,textAlign:getComputedStyle(input).textAlign};
          input.value='Hello, inspect the model runtime';
          input.dispatchEvent(new Event('input',{bubbles:true}));
          const english={dir:input.dir,textAlign:getComputedStyle(input).textAlign};
          addMessage('user','\u0633\u0644\u0627\u0645\u060c \u0627\u06cc\u0646 \u06cc\u06a9 \u0622\u0632\u0645\u0648\u0646 RTL \u0648\u0627\u0642\u0639\u06cc \u062f\u0631 \u0686\u062a \u0627\u0633\u062a');
          const bubble=document.querySelector('#messages .message:last-child');
          const content=bubble.querySelector('.message-content');
          const rtlMessage={dir:content.dir,flexDirection:getComputedStyle(bubble).flexDirection,textAlign:getComputedStyle(content).textAlign};
          addMessage('assistant','Hello, this is an LTR rendering test');
          const ltrBubble=document.querySelector('#messages .message:last-child');
          const ltrContent=ltrBubble.querySelector('.message-content');
          const ltrMessage={dir:ltrContent.dir,flexDirection:getComputedStyle(ltrBubble).flexDirection,textAlign:getComputedStyle(ltrContent).textAlign};
          effort.value='low';
          effort.dispatchEvent(new Event('change',{bubbles:true}));
          return {before,persian,english,rtlMessage,ltrMessage,effortSelected:effort.value};
        }"""
        page = parse_evaluate_result(
            await call("browser_evaluate", {"function": evaluate_script, "format": "json"})
        )

        require(page["before"]["viewActive"], "Agent view did not become active.")
        require(page["before"]["inspectorVisible"], "Agent inspector is not visible.")
        require(page["before"]["inspectorWidth"] >= 240, "Desktop inspector width is too small.")
        require(not page["before"]["effortDisabled"], "Effort selector should be enabled for Qwen4.")
        require(
            {x["value"] for x in page["before"]["efforts"] if not x["disabled"]}
            >= {"default", "low", "high", "xhigh", "off"},
            "Runtime capabilities did not enable the supported effort values.",
        )
        require(page["before"]["model"] != "—", "Active model name is missing.")
        require(page["before"]["context"] != "—", "Live context size is missing.")
        require(page["before"]["cpu"] != "—", "System CPU usage is missing.")
        require(page["before"]["ram"] != "—", "System RAM usage is missing.")
        require(page["before"]["ramFree"] != "—", "Available RAM is missing.")
        require(page["before"]["gpuMemory"] != "—", "GPU memory usage is missing.")
        require(page["persian"]["dir"] == "rtl" and page["persian"]["textAlign"] == "right", "Persian composer is not RTL.")
        require(page["english"]["dir"] == "ltr" and page["english"]["textAlign"] == "left", "English composer is not LTR.")
        require(
            page["rtlMessage"] == {"dir": "rtl", "flexDirection": "row-reverse", "textAlign": "right"},
            "Persian chat bubble is not RTL.",
        )
        require(
            page["ltrMessage"] == {"dir": "ltr", "flexDirection": "row", "textAlign": "left"},
            "English chat bubble is not LTR.",
        )
        require(page["effortSelected"] == "low", "Effort selector did not retain the selected value.")
        report["checks"]["desktop"] = page

        console = await call("browser_console_messages", {"level": "error", "all": True})
        require(not re.search(r"\bErrors:\s*[1-9]", console), f"Browser console errors: {console[:1200]}")
        report["checks"]["desktop_console_errors"] = 0

        await call("browser_resize", {"width": 390, "height": 844})
        responsive_script = "() => { const p=document.querySelector('.agent-inspector'), c=document.querySelector('.chat-panel'), a=document.querySelector('.agent-layout'); return {width:innerWidth,inspectorDisplay:getComputedStyle(p).display,inspectorWidth:p.getBoundingClientRect().width,chatHeight:c.getBoundingClientRect().height,layoutHeight:a.getBoundingClientRect().height,documentScrollWidth:document.documentElement.scrollWidth}; }"
        responsive = parse_evaluate_result(
            await call("browser_evaluate", {"function": responsive_script, "format": "json"})
        )
        require(responsive["inspectorWidth"] > 0, "Inspector is hidden on mobile.")
        require(responsive["chatHeight"] > 0, "Chat panel has no mobile height.")
        require(
            responsive["documentScrollWidth"] <= responsive["width"],
            "Mobile layout introduces horizontal overflow.",
        )
        report["checks"]["mobile"] = responsive

        final_console = await call("browser_console_messages", {"level": "error", "all": True})
        require(not re.search(r"\bErrors:\s*[1-9]", final_console), f"Mobile browser console errors: {final_console[:1200]}")
        report["checks"]["mobile_console_errors"] = 0
        report["status"] = "passed"
        return_code = 0
    except Exception as exc:
        report["status"] = "failed"
        report["error"] = f"{type(exc).__name__}: {exc}"
        return_code = 1
    finally:
        if browser is not None:
            await mcp_manager.disconnect_server("playwright")
        report["finished_at"] = time.strftime("%Y-%m-%dT%H:%M:%S")
        report_path = REPORT_DIR / f"agent-workbench-browser-{time.strftime('%Y%m%d-%H%M%S')}.json"
        report_path.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"BROWSER_E2E_STATUS={report['status']}")
        print(f"BROWSER_E2E_REPORT={report_path}")
        if "error" in report:
            print(f"BROWSER_E2E_ERROR={report['error']}")
        if return_code == 0:
            print(json.dumps(report["checks"], ensure_ascii=True, indent=2))
    return return_code


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main()))
