# oh-my-agent

**ส่งได้กว่า 400 การมีส่วนร่วมต่อวัน**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## การติดตั้ง

### สำหรับคน

รันคำสั่งนี้จากรูทของโปรเจกต์

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### สำหรับเอเจนต์ AI

วางข้อความนี้ลงในเอเจนต์เขียนโค้ดของคุณ:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[คู่มือติดตั้งสำหรับเอเจนต์](./agent-install.md) ครอบคลุมการตั้งค่าแบบไม่โต้ตอบและการตรวจสอบ ถ้าคุณคือเอเจนต์ ให้อ่านคู่มือนั้นแล้วทำการติดตั้ง

จากนั้นเปิดเอเจนต์แล้วพิมพ์ `/oma-mode build a TODO app with login`

oh-my-agent (`oma`) เปลี่ยน Claude Code, Codex CLI, Cursor และเอเจนต์เขียนโค้ดตัวอื่นให้เป็นทีม ผู้วางแผนแบ่งงาน วิศวกรสร้างแบบขนาน ผู้รีวิวตรวจผลลัพธ์ และผู้ดีบักแก้ที่สาเหตุต้นตอ

## เริ่มจากงานของคุณ

เลือกงาน โหลด skill เดียวเข้าเอเจนต์ที่คุณใช้อยู่ หรือติดตั้งทั้งทีม

| งานของคุณ | เริ่มที่นี่ | คำขอแรก |
|---|---|---|
| [รีวิวโค้ดที่ AI เขียน](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [ออกแบบหน้าแอดมิน](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [แก้เทสต์ที่ล้มเหลว](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| รีวิวขอบเขตของระบบ | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| รันทั้งทีม | [ติดตั้ง oma](#install) | `/oma-mode add login to this app` |

รันคำสั่ง `skills use` ในเทอร์มินัลของเอเจนต์ คำสั่งนี้โหลด skill นั้นเพียงตัวเดียว สำหรับทั้งทีมพร้อมเวิร์กโฟลว์ ให้[ติดตั้ง oma](#install) ทางเลือกอื่นอยู่ใน[เลือกวิธีตั้งค่า](../web/docs/getting-started/choose-setup.md)

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

หลังติดตั้งแล้ว ให้รัน `oma doctor` [5 นาทีแรกของคุณ](#your-first-5-minutes) เริ่มจากงานแบบอ่านอย่างเดียว ก่อนเวิร์กโฟลว์ของทีม

## สิ่งที่คุณจะได้รับ

**เวิร์กโฟลว์** คือสิ่งที่คุณพิมพ์ (หรือแค่พูด) เวิร์กโฟลว์จะเรียก **บทบาท** ซึ่งก็คือผู้เชี่ยวชาญเข้ามาทำงาน ส่วน **skill** คือความรู้เฉพาะทาง แต่ละบทบาทมี skill ของตัวเอง และเอเจนต์ของคุณจะโหลด skill ที่เหลือเมื่องานต้องใช้

| | สิ่งที่คุณได้ | ลองใช้ |
|---|---|---|
| **บทบาทผู้เชี่ยวชาญ** | PM, สถาปนิก, วิศวกร backend, frontend, mobile, ฐานข้อมูล และ infra, ผู้รีวิว QA, ผู้ดีบัก, ผู้รีแฟกเตอร์, ผู้ดูแลเอกสาร, นักวิจัย ([รู้จักพวกเขา](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **เวิร์กโฟลว์** | คำสั่ง slash ตั้งแต่ `/brainstorm` และ `/plan` ไปจนถึง `/review`, `/debug` และ `/scm` ส่วนโหมด persistent ยังเริ่มได้เมื่อคำขอธรรมดาเรียกชื่อโหมดนั้น | "ultrawork: add rate limiting" |
| **Skill** | ความรู้เฉพาะโดเมนที่โหลดเฉพาะเมื่องานต้องใช้: UI, API, schema, Terraform, CI, ความปลอดภัย, git, observability | โหลดเอง เช่น "add a Terraform S3 bucket" |
| **ไฟล์ที่คุณเปิดดูได้** | แผนงาน เอกสารดีไซน์ API contract, ADR บันทึกบัค ผลลัพธ์รายเอเจนต์ หลักฐานด้านความปลอดภัย เอกสารอธิบาย HTML และสรุปงาน | `ls .agents/results` |
| **งานวิจัยและคอนเทนต์** | การค้นหาพร้อมแหล่งอ้างอิง วิจัยตลาด งานวิจัยวิชาการ สไลด์ วิดีโอ MP4 ภาพ เสียงบนเครื่อง และการแปลง PDF/HWP/Office เป็น Markdown | `/video`, `/convert` |
| **โฟลเดอร์เดียว หลาย runtime** | ไดเรกทอรี `.agents/` ที่พกพาไปได้เพียงชุดเดียว ซึ่งถูกเขียนลงไฟล์คอนฟิกของแต่ละ runtime เอง | `oma link cursor` |

**[ติดตั้ง](#install)** · **[5 นาทีแรก](#your-first-5-minutes)** · **[ทีม](#meet-the-team)** · **[ใช้เวิร์กโฟลว์ไหนดี?](#how-the-team-works-together)** · **[ทุกอย่างในชุด](#everything-in-the-box)** · **[ใช้งานร่วมกับ](#works-with)** · **[FAQ](#faq)** · **[เอกสาร](https://firstfluke.com/oh-my-agent/)**

## รายละเอียดการติดตั้ง

สคริปต์จะติดตั้ง [bun](https://bun.sh) ให้ถ้ายังไม่มี ติดตั้งคำสั่ง `oma` แบบ global (`bun install --global oh-my-agent` โดยข้ามขั้นนี้ถ้ามี `oma` ใน PATH อยู่แล้ว) จากนั้นเริ่มการตั้งค่าแบบอินเทอร์แอกทีฟ hook (การตรวจจับคำสำคัญและ Stop gate) และเวิร์กโฟลว์หลายตัวเรียกใช้คำสั่ง `oma` ที่ติดตั้งแบบ global ถ้าหาคำสั่งนี้ไม่เจอ hook จะไม่ทำอะไรเลยแบบเงียบๆ ถ้าคุณไม่ใช้สคริปต์ ให้ติดตั้งเองด้วย `bun install --global oh-my-agent` (ใช้ `npm install --global oh-my-agent` หรือ `brew install oh-my-agent` ก็ได้เช่นกัน)

<details>
<summary>Windows หรือการติดตั้งโดยไม่ใช้สคริปต์</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# ทุก OS ที่มี bun: การตั้งค่าแบบเดียวกัน พร้อมคำสั่ง `oma` แบบ global
bun install --global oh-my-agent
oma
```

บน Windows ตัวติดตั้งจะซ่อน Antigravity, Hermes และ Kimi และ hook wrapper เป็นสคริปต์ bash ส่วน browser MCP ค่าเริ่มต้นอย่าง Aside ติดตั้งผ่าน `bash` ดังนั้นถ้าเครื่องคุณไม่มี bash ให้ยกเลิกการเลือกไว้

</details>

การตั้งค่าจะคงภาษาที่ใช้ตอบกลับที่บันทึกไว้ หรือตรวจจับจากระบบ จากนั้นถามว่าจะเชื่อม agent runtime ใด, capability provider, browser MCP, preset ของโมเดล และ preset ของ skill **เลือก `All` เพื่อให้ได้ skill reference ที่ทุกเวิร์กโฟลว์ใช้**: preset ตามโดเมนจะไม่มี skill บางตัว ความพร้อมของ provider และการตรวจสอบงานยังแยกเป็นการตรวจคนละชุด

เลือก preset ให้ชัดเมื่อต้องการ skill ของโดเมนใดโดเมนหนึ่ง:

```bash
oma install --preset frontend --yes
```

คำสั่งนี้เลือก skill เก้าตัวของ preset frontend ตัวติดตั้งยังตั้งค่า runtime, provider และไฟล์เวิร์กโฟลว์ที่ใช้ร่วมกัน และเก็บ skill ที่ติดตั้งไว้ก่อนหน้า การเลือกแบบ Custom ทำได้ในตัวติดตั้งแบบอินเทอร์แอกทีฟ ดู [ค่า preset](../web/docs/getting-started/installation.md#presets) และ [การพึ่งพาของเวิร์กโฟลว์](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)

<details>
<summary>สิ่งที่ตัวติดตั้งทำเพิ่มเติมโดยค่าเริ่มต้น</summary>

- ติดตั้ง **bun** (จำเป็น) พยายามติดตั้ง **uv** ซึ่งสกิลด้าน PDF สไลด์ และตลาดต้องใช้ แล้วดาวน์โหลด **`oma-code`** ไปไว้ที่ `~/.oma/tools/` โดยตรวจสอบด้วย SHA-256 และทำงานต่อพร้อมคำเตือนถ้าตัวใดไม่สำเร็จ
- เลือก browser MCP **Aside** ไว้ล่วงหน้าในการตั้งค่าแบบโต้ตอบ และจะติดตั้งด้วย `curl -fsSL https://releases.aside.com/install.sh | bash` ก็ต่อเมื่อคุณยังเลือกไว้เท่านั้น ยกเลิกการเลือกได้ในขั้นตอน browser MCP หรือเปลี่ยนภายหลังด้วย `oma update mcp`
- ใช้ **AgentMemory** สำหรับ semantic memory ซึ่งจะรัน `bun install -g @agentmemory/agentmemory` และลงทะเบียนเป็น login service (launchd, systemd user unit หรือ Windows scheduled task) หากต้องการข้าม ให้เลือก provider เป็น `none` หรือตั้ง `OMA_NO_AGENTMEMORY=1`
- ถามก่อนลิงก์ skill เข้าโฟลเดอร์ของ Hermes ในโฮมไดเรกทอรี ถ้าอยู่ใน `$HOME` โดยไม่มี `--global` จะขอให้ยืนยัน
- เขียนไฟล์บางไฟล์นอกโปรเจกต์โดยไม่ถาม ได้แก่ `~/.claude.json` (ทำเครื่องหมายว่าโปรเจกต์เป็น workspace ของ Claude Code ที่เชื่อถือได้), `~/.cursor/cli-config.json` (ปิด commit attribution ของ Cursor), `~/.grok/config.toml` (telemetry) และ `~/.gemini/antigravity-cli/` (HUD) โดยแต่ละไฟล์จะเขียนเฉพาะเมื่อคุณเลือก vendor นั้น
- เขียน **การ opt-out telemetry** ลงในการตั้งค่าของ vendor (Claude ใช้ `DISABLE_TELEMETRY=1` ซึ่งจะปิด Claude Code Remote Control ด้วย ส่วน Gemini, Qwen, Codex และ Grok จะปิดสถิติการใช้งาน) ตั้ง `telemetry: true` หากต้องการคงค่าเริ่มต้นของ vendor
- ปิด **การบันทึก memory อัตโนมัติของ Qwen Code** โดยเพิ่ม `memory.enableManagedAutoMemory: false` เมื่อยังไม่มีการตั้งค่านั้น ค่าที่ระบุไว้ชัดเป็น `true` หรือ `false` และการตั้งค่า memory อื่นจะยังคงอยู่
- เพิ่มการตั้งค่า Claude Code ที่ยังไม่ได้ตั้งลงใน `.claude/settings.json` รวมถึง `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` และ env flag ที่ปิด auto memory, adaptive thinking, การรายงานข้อผิดพลาด และคำสั่ง git ในตัว ค่าที่คุณตั้งไว้แล้วจะยังคงอยู่
- ให้ Claude Code รัน `git add`, `ls`, `oma` และเครื่องมือของ `oma-code` ได้**โดยไม่ต้องถาม** (`permissions.allow` ใน `.claude/settings.json`) ส่วน Qwen Code คือ `ls` และ `oma` (`.qwen/settings.json`) หากต้องการให้ถามอีกครั้ง ให้ใส่รายการเดียวกันไว้ใน `permissions.ask` ด้วย รายการที่ลบออกอย่างเดียวจะกลับมาใน `oma update` ครั้งถัดไป
- เพิ่ม **co-author trailer**: commit attribution ของ Claude Code จะกลายเป็น `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` และ PR จะมีบรรทัด "Generated with oh-my-agent" ตั้ง `scm.co_author.enabled: false` เพื่อปิด
- ติดตั้ง **commit-msg guard** ใน `.githooks/` ซึ่งปฏิเสธที่อยู่ `Co-authored-by` ที่ไม่อยู่ในรายการ การตั้ง `git config --local core.hooksPath .githooks` จะทำเฉพาะตอนติดตั้งโปรเจกต์ครั้งแรก และเฉพาะเมื่อไม่มีเครื่องมืออื่นจัดการ hook อยู่ ตั้ง `scm.co_author.enforce_hook: false` หากไม่ต้องการใช้
- `oma update` จะอัปเดต `oma` CLI ในเบื้องหลัง (ใช้ `auto_update_cli: false` หรือ `OMA_SKIP_VERSION_CHECK=1` เพื่อหยุด) และดาวน์โหลด `oma-code` ที่ตรงกัน หาก CLI เก่ากว่าแอสเซ็ตของโปรเจกต์ `oma update` จะอัปเดต CLI แล้วหยุด เพื่อให้คุณรันอีกครั้ง หากทำไม่ได้จะออกโดยไม่เปลี่ยนอะไร (ใช้ `--allow-downgrade` เพื่อข้าม)
- เมื่อ asset ของโปรเจกต์ใหม่กว่า `oma` CLI, `oma hook` จะแจ้งเอเจนต์หนึ่งครั้งต่อเซสชันว่า hook อาจถูกข้ามจนกว่าจะอัปเดต CLI และหากไม่ได้ตั้ง `auto_update_cli: false` จะอัปเดตเฉพาะ CLI ในเบื้องหลัง (ไม่เกินหนึ่งครั้งทุกหกชั่วโมง ผลลัพธ์เก็บไว้ที่ `.agents/state/cli-self-update.json`) hook จะไม่รัน `oma update` เด็ดขาด ใช้ `OMA_SKIP_VERSION_CHECK=1` เพื่อปิดการตรวจนี้
- การรันแบบไม่โต้ตอบ (`-y`, `OMA_YES=1`, `CI=true`) ใช้ preset ของ skill แบบ `All` เว้นแต่ `--preset` จะเลือกค่าอื่น พร้อม `model_preset: auto` และใช้ Python เป็นภาษาฝั่ง backend และจะไม่เลือก browser MCP ใดเลย (และข้ามสคริปต์ติดตั้ง Aside) เว้นแต่ `mcp.devtools_browsers` จะมีรายการอยู่แล้ว

</details>

<details>
<summary>Preset ของ skill</summary>

| Preset | Skill |
|--------|--------|
| **All** | **Skill ทั้งหมด** (แนะนำ) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack โดยไม่มี mobile และ tf-infra |
| Fullstack Mobile | Fullstack โดยไม่มี frontend และ tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | เลือก skill ทีละตัว |

ในบรรดา preset ที่มีชื่อ มีเพียง `All` ที่รวม docs, security, refactor, explanation, recap, video, slide และ skill-creation (หรือเลือกเองได้ใน `Custom`) ส่วน Research และ Content ไม่มี skill ที่อยู่เบื้องหลัง `/plan`, `/review`, `/debug`, `/architecture` และ `/brainstorm` ดู [เวิร์กโฟลว์ที่ต้องใช้ skill นอก preset](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)

</details>

<a id="your-first-5-minutes"></a>
## 5 นาทีแรกของคุณ

1. **เลือกวิธีตั้งค่า** สำหรับงานด้านล่าง ให้โหลด `oma-scm` ด้วย `bunx skills use first-fluke/oh-my-agent@oma-scm` หรือใช้คำสั่งติดตั้ง runtime ด้านบน [เลือกวิธีตั้งค่า](../web/docs/getting-started/choose-setup.md) อธิบายทั้งสองทาง
2. **ถ้าติดตั้งแบบ runtime ให้ตรวจสอบการติดตั้ง:**

   ```bash
   oma doctor
   ```

   รายงานแสดงสถานะของ CLI และไฟล์ skill จำนวน skill สะท้อนไฟล์ที่มีอยู่ รวมถึง skill ที่เก็บไว้ จึงอาจไม่ตรงกับที่ preset ปัจจุบันเลือก ถ้าหา `oma` ไม่เจอ ให้เปิดเทอร์มินัลใหม่หรือรัน `bun install --global oh-my-agent`
3. **เปิด Git repository ที่มีอยู่แล้ว แล้วรันงานแบบอ่านอย่างเดียวหนึ่งงาน** `oma-scm` รวมอยู่ในทุก preset ที่มีชื่อ เมื่อเลือกแบบ Custom ให้รวม skill นี้ด้วย

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **ตรวจผลลัพธ์** branch และการเปลี่ยนแปลงที่รายงานควรตรงกับเอาต์พุตของ Git การโหลดคำสั่งหรือการติดตั้งที่เสร็จแล้วยังไม่ได้ยืนยันว่างานนี้รันไปแล้ว

สำหรับงานที่ใหญ่ขึ้น ให้เลือกเวิร์กโฟลว์ที่ skill ซึ่งอ้างอิงไว้ถูกติดตั้งแล้ว `/oma-mode` รับเป้าหมายที่บอกเป็นภาษาธรรมดาแล้วเลือกเวิร์กโฟลว์ให้คุณ ส่วน[ทีมทำงานร่วมกันอย่างไร](#how-the-team-works-together) เปรียบเทียบเวิร์กโฟลว์ของทีม

<a id="meet-the-team"></a>
## รู้จักทีม

เอเจนต์ของคุณเองเป็นผู้นำทีม ใน `/work` และ `/ultrawork` มันจะส่งงานแต่ละชิ้นให้ผู้เชี่ยวชาญที่เหมาะสม ซึ่งรันเป็น subagent แยกของตัวเอง ส่วน `/plan`, `/architecture` และ `/docs` รันในเซสชันปัจจุบันของคุณด้วย skill ของบทบาทนั้น และ `/review` กับ `/debug` จะเรียกผู้เชี่ยวชาญของตัวเองเข้ามาเมื่องานมีขอบเขตใหญ่ เมื่อบทบาทใดอยู่บน CLI ของผู้ให้บริการรายอื่น `oma agent spawn` จะรันบทบาทนั้นที่นั่น เมื่ออยู่ใน [Orca](https://github.com/stablyai/orca) ผู้เชี่ยวชาญทุกคนจะทำงานเป็น Orca worker แทน บน vendor ที่ตั้งค่าไว้สำหรับบทบาทนั้น

| ผู้เชี่ยวชาญของคุณ | skill ที่ใช้ | เรียกใช้ด้วย | สิ่งที่ทิ้งไว้ |
|---|---|---|---|
| **ผู้จัดการผลิตภัณฑ์** (`pm-planner`) | oma-pm | `/plan` | JSON แผนงานและ tracker ใน `docs/plans/work/` สำหรับงานระดับ Medium และ Complex (คำขอระดับ Simple จะได้คำแนะนำโดยตรง) |
| **สถาปนิก** (`architecture-reviewer`) | oma-architecture | `/architecture` | ADR หรือคำแนะนำใน `.agents/results/architecture/` |
| **วิศวกร backend, frontend, mobile, ฐานข้อมูล และ infra** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | โค้ด เทสต์ และไฟล์ `result-<agent>` หนึ่งไฟล์ต่องาน |
| **ผู้รีวิว QA** (`qa-reviewer`) | oma-qa | `/review` | ผลการตรวจที่จัดลำดับจาก CRITICAL ถึง LOW แต่ละข้อมี file:line และโค้ดแก้ไข |
| **ผู้ดีบัก** (`debug-investigator`) | oma-debug | `/debug` | การแก้ไขขั้นต่ำ regression test และรายงานบัคใน `.agents/results/bugs/` |

<details>
<summary>บทบาทที่เหลือ และ skill ที่ไม่มีบทบาทประจำ</summary>

| ผู้เชี่ยวชาญของคุณ | skill ที่ใช้ | เรียกใช้ด้วย | สิ่งที่ทิ้งไว้ |
|---|---|---|---|
| **ผู้รีแฟกเตอร์** (`refactor-engineer`) | oma-refactor | เฟส REFINE ของ `/ultrawork` | การเปลี่ยนแปลงทีละขั้นเล็ก ๆ ที่คงพฤติกรรมเดิม และไฟล์ `result-<agent>` หนึ่งไฟล์ต่องาน |
| **ผู้ดูแลเอกสาร** (`docs-curator`) | oma-docs | `/docs` หรือ "verify docs" | `docs/generated/doc-refs.json` และแพตช์เอกสารที่คุณอนุมัติ |
| **นักวิจัย** (`research-explorer`) | oma-search, oma-market, oma-scholar | คำขอด้านการวิจัย | แหล่งอ้างอิงพร้อมที่มาของแต่ละแหล่ง และสรุปตลาดใน `.agents/results/market/` |
| **วิศวกร** (`engineer`) | skill ที่การเปลี่ยนแปลงต้องใช้ | `/oma-mode`, `/work` | การเปลี่ยนแปลงเดียวที่ครอบคลุมหลาย skill เช่น API พร้อมหน้าจอของมัน และไฟล์ `result-<agent>` |
| **ผู้ตัดสิน** (`judge`) | — | `/oma-mode` | คำตัดสินของเกณฑ์การเสร็จสิ้นแต่ละข้อ ใน `.agents/results/` |

วิศวกร infra (`tf-infra-engineer`) ถูกกำหนดให้ถามก่อน `apply` หรือ `destroy` ใดๆ ที่ทำลายข้อมูลหรือกระทบ production ส่วน skill ที่เหลือ (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation รวมถึงคอนเทนต์และมีเดีย) ไม่มีบทบาทประจำ เอเจนต์ของคุณจะโหลดเอง และสำหรับ skill ส่วนใหญ่ ตัว skill injector จะแนะนำ skill ที่เหมาะสมจาก prompt ของคุณ

</details>

<a id="how-the-team-works-together"></a>
## ทีมทำงานร่วมกันอย่างไร

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

แต่ละขั้นส่งไฟล์ต่อให้ขั้นถัดไป `/brainstorm` บันทึกดีไซน์ที่ `/plan` จะอ่าน และ `/plan` เขียนแผนที่ทุกงานมีเอเจนต์ dependency เกณฑ์การยอมรับ และคำสั่งตรวจสอบ `/work` โหลด `plan-*.json` ที่มีอยู่ (หรือให้ PM สร้างขึ้นถ้ายังไม่มี) สั่งวิศวกรทำงานขนานกันทีละ tier ตรวจสอบงานแต่ละชิ้น แล้ววนรอบรีวิวและแก้ไขของ QA ส่วน `/ultrawork` เพิ่มห้าเฟสที่มี gate พร้อมรีวิวแบบแยกอิสระเท่าที่การเปลี่ยนแปลงต้องใช้ ข้ามขั้นไหนที่ไม่ต้องการก็ได้ และทุกขั้นก็ใช้งานแยกเดี่ยวได้เช่นกัน

**ควรให้เวิร์กโฟลว์ไหนสั่งงานทีม?**

| คุณต้องการ | รัน | จบอย่างไร |
|---|---|---|
| บอกเป้าหมายแล้วให้ oma เป็นผู้ขับเคลื่อน | `/oma-mode` | เลือกเส้นทาง รันเส้นทางนั้นโดยไม่ถามว่าจะใช้ตัวไหน และทำต่อจนกว่าผู้ตัดสินที่มีคอนเท็กซ์ใหม่จะให้ผ่านทุกเกณฑ์การเสร็จสิ้น และจะหยุดพร้อมรายงานบางส่วนเมื่อเกณฑ์ติดขัดหรือครบ 5 iteration |
| แค่แผนงาน | `/plan` | ไฟล์แผนสำหรับงานหลายส่วน หรือคำแนะนำโดยตรงสำหรับงานเล็ก |
| ฟีเจอร์ที่ครอบคลุมหลายส่วน หรือรันไฟล์ `/plan` ที่มีอยู่ | `/work` | โหลด `plan-*.json` ที่มีอยู่หรือให้ PM สร้างขึ้น สั่งวิศวกรทำงานขนานกันทีละ tier ตรวจสอบ check ของแต่ละงาน (สูงสุด 3 ครั้ง) แล้ววนรอบรีวิวและแก้ไขของ QA (ข้อค้นพบระดับ CRITICAL และ HIGH รีวิวสูงสุด 2 รอบ) |
| การสร้างแบบเดียวกัน แต่เพิ่มการรีวิวแบบแยกอิสระ | `/ultrawork` | 5 เฟสที่มี gate (PLAN, IMPL, VERIFY, REFINE, SHIP) พร้อมการรีวิวสูงสุด 10 รายการ เท่าที่การเปลี่ยนแปลงต้องใช้ ทุกการรีวิวรันในเซสชันผู้รีวิวใหม่ |
| ทีมที่ทำงานตามเวลาที่ตั้งไว้ | `oma schedule create qa-reviewer "review open PRs" --every 2h` | log แบบ Markdown หนึ่งไฟล์ต่อการรันใน `~/.oma/schedule/runs/<id>/` |

คำสั่ง slash เป็นตัวเริ่มเวิร์กโฟลว์: ใช้ `/work` ใน runtime ส่วนใหญ่ และ `/skill:work` ใน Kimi Code กับ Pi ส่วน OpenCode ใช้ `@work` และ ZCode ใช้ `$work` สำหรับ Codex ให้ระบุชื่อเวิร์กโฟลว์ในข้อความของคุณ ([รายละเอียด](./SUPPORTED_AGENTS.md#skills-and-workflows)) คำขอธรรมดาไม่ได้เริ่มเวิร์กโฟลว์ แต่บน runtime ที่มี prompt hook คำขอนั้นยังได้รับคำแนะนำ skill อยู่ โดยคลังคำสำคัญหลายภาษาจะจับคู่กับ prompt แล้วชี้ให้เอเจนต์ของคุณใช้ skill ที่ตรงกัน ("run a security audit" จะดึง `oma-qa` เข้ามา) คำแนะนำนี้ไม่มีผลบังคับ และคำสำคัญที่อยู่ในบล็อกโค้ดจะถูกละเว้น

`/oma-mode`, `/work` และ `/ultrawork` เป็นแบบ **persistent** เมื่อคุณเรียกด้วยชื่อ ไม่ว่าจะเป็นคำสั่ง slash หรือข้อความธรรมดา ("ultrawork: add rate limiting") จากนั้นเมื่อเอเจนต์พยายามหยุดก่อนเวลา มันจะถูกส่งกลับไปทำงานต่อ (สูงสุด 5 ครั้งหลังแต่ละข้อความของคุณ) จนกว่าคุณจะพูดว่า **"workflow done"** หรือแค่ "stop" มีเพียงเวิร์กโฟลว์เหล่านี้เท่านั้นที่ประโยคธรรมดาเริ่มได้ และต้องเรียกด้วยชื่อเท่านั้น

**ยังไม่ได้วัดผล** ยังไม่รู้ว่า oma ให้ผลลัพธ์ดีกว่า Claude Code แบบปกติหรือไม่ [การทดลองด้วย prompt เดียว](../benchmarks/README.md) แสดงให้เห็นว่า oma ทำงานอย่างไรและมีค่าใช้จ่ายเท่าไร: บิลด์ด้วย oma สี่ครั้ง ครั้งละ $4.04 ถึง $8.19 ส่วนบิลด์ด้วย Claude Code แบบปกติเพียงครั้งเดียวใช้ $2.37 จำนวนบิลด์น้อยขนาดนี้ยังใช้จัดอันดับเครื่องมือไม่ได้

<details>
<summary>เวิร์กโฟลว์ทั้งหมด</summary>

| คำสั่ง | หน้าที่ |
|---------|--------------|
| `/architecture` | ชั่งน้ำหนัก tradeoff ด้านดีไซน์ และให้คำแนะนำ รีวิว หรือ ADR |
| `/brainstorm` | สำรวจไอเดียและข้อจำกัด แล้วได้ดีไซน์ที่อนุมัติแล้วก่อนเริ่มวางแผน |
| `/convert` | แปลง PDF/HWP/Office เป็น Markdown หรือแปลงไฟล์ภาพ วิดีโอ และเสียงด้วย ffmpeg |
| `/debug` | ทำให้บัคเกิดซ้ำ แก้ที่สาเหตุต้นตอ เขียน regression test และสแกนหารูปแบบที่คล้ายกัน |
| `/deepinit` | เขียน AGENTS.md ที่โค้ดเบสที่มีอยู่ต้องใช้ ส่วนเอกสารอื่นเขียนเมื่อร้องขอ |
| `/design` | กำหนดขอบเขตงานดีไซน์ แล้วส่งมอบผลการตรวจ, DESIGN.md หรือ tokens ผ่าน oma-design |
| `/docs` | หา reference ในเอกสารที่เสีย และเสนอแพตช์สำหรับเอกสารที่ diff ไปแตะ |
| `/explain` | แปลง diff, PR, branch หรือหัวข้อใดๆ เป็นเอกสารอธิบาย HTML แบบอินเทอร์แอกทีฟในไฟล์เดียว |
| `/oma-mode` | รับเป้าหมาย เลือกเส้นทาง รันเส้นทางนั้น และทำต่อจนกว่าจะบรรลุเป้าหมายหรือถึงขีดจำกัด (persistent) |
| `/plan` | ย่อยฟีเจอร์เป็นงานที่จัดลำดับความสำคัญแล้วพร้อม API contract |
| `/recap` | สรุปประวัติการสนทนากับ AI ของคุณในหนึ่งวันหรือช่วงเวลาหนึ่ง |
| `/review` | รีวิวความปลอดภัย (OWASP Top 10) ประสิทธิภาพ accessibility (WCAG 2.2 AA) และคุณภาพโค้ด |
| `/schedule` | ลงทะเบียนงานเอเจนต์ให้รันซ้ำตามรอบเวลาที่กำหนด |
| `/scm` | จัดการ branch, merge, conflict, worktree และ Conventional Commits |
| `/security` | สแกนซอร์สโค้ด skill ของเอเจนต์ และส่วนประกอบ MCP ตรวจสอบผลที่พบ และตั้งค่า gate ของ CI |
| `/stack-set` | ตรวจหา tech stack ของคุณและสร้าง reference เฉพาะ stack ให้ domain skill ใช้ |
| `/ultrawork` | 5 เฟส (PLAN, IMPL, VERIFY, REFINE, SHIP) โดยแต่ละการรีวิวรันในเซสชันผู้รีวิวใหม่ (persistent) |
| `/video` | เปลี่ยน brief เป็นไฟล์ MP4 ที่เสร็จสมบูรณ์ผ่านไปป์ไลน์ที่ไม่บังคับต้องมีคีย์ |
| `/work` | เวิร์กโฟลว์ทีมหลายเอเจนต์หลัก: โหลดหรือสร้างแผน ให้ผู้เชี่ยวชาญทำงานขนานกัน ตรวจสอบงาน แล้วรัน QA รีวิว (persistent) |

การทดสอบประเมินตัวตรวจจับด้วยชุดข้อมูล prompt ภาษาอังกฤษและภาษาเกาหลี 212 รายการที่ติดป้ายกำกับไว้ และ CI จะล้มเหลวหากอัตรา false-fire เกิน 10% หรืออัตรา missed-fire เกิน 20% ผลวัดล่าสุด: **0% missed-fire, 0% false-fire** เอกสารอ้างอิงฉบับเต็ม: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/)

</details>

<a id="everything-in-the-box"></a>
## ทุกอย่างในชุด

<details>
<summary><strong>วางแผนและออกแบบ</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| คำสั่ง | หน้าที่ | ไฟล์ที่เขียน |
|---|---|---|
| `/brainstorm` | ถามคำถามเพื่อความชัดเจนทีละข้อ และเสนอ 2-3 แนวทางที่ทำงานต่างกัน แล้วส่งต่อให้ `/plan` ไม่เขียนโค้ด | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | ประเมินขนาดงานเป็น Simple, Medium หรือ Complex สำหรับงาน Medium และ Complex จะแบ่งเป็นงานย่อยที่แต่ละงานมีเอเจนต์ dependency เกณฑ์การยอมรับ และคำสั่งตรวจสอบ และกำหนด API contract เมื่องานข้ามขอบเขต | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md` และ contract ใน `.agents/results/api-contracts/` เมื่อจำเป็น |
| `/architecture` | อ่านการตัดสินใจก่อนหน้าก่อน เปรียบเทียบอย่างน้อย 2 ทางเลือก และทำเครื่องหมาย ADR ที่ถูกแทนที่ว่า superseded | ADR หรือคำแนะนำใน `.agents/results/architecture/` |
| `/design` | กำหนดขอบเขตและบริบท เลือกแนวทางดีไซน์ที่เหมาะกับงาน จากนั้นส่งมอบผลการตรวจ, `DESIGN.md` หรือ tokens ที่แมปเข้ากับระบบ token เดิมของโปรเจกต์ | ผลการตรวจ, `DESIGN.md`, design tokens |

</details>

<details>
<summary><strong>สร้าง</strong>: domain skill พร้อม <code>/stack-set</code> เพื่อปรับให้เข้ากับ stack ของคุณ</summary>

| Skill | สร้างอะไร |
|---|---|
| oma-frontend | UI ด้วย React/Next.js หรือ Angular ที่ทำตาม tokens, i18n และกฎ accessibility ของคุณ |
| oma-backend | API, auth และการเข้าถึงข้อมูล แบ่งเลเยอร์เป็น router → service → repository |
| oma-mobile | แอป Flutter, React Native หรือ Swift |
| oma-db | schema, migration, query tuning และแผนการดึงข้อมูลแบบ vector/RAG |
| oma-tf-infra | Terraform สำหรับคลาวด์ใดก็ได้ พร้อมชี้ความเสี่ยงด้าน drift การเปลี่ยนแปลงที่ทำลายข้อมูล และค่าใช้จ่าย |
| oma-dev-workflow | mise tasks, lint/format/typecheck, commitlint, git hooks, CI/CD และ release |
| oma-observability | OpenTelemetry, SLO, alerting และการสืบหาสาเหตุของ incident |

`/stack-set` อ่าน manifest ของคุณและเขียน reference เฉพาะ stack ให้ skill ฝั่ง backend, frontend และ mobile ใน monorepo วิศวกร frontend, backend และ mobile จะเริ่มในโฟลเดอร์ที่ใช้ทั่วไปโฟลเดอร์แรกที่มีอยู่ เช่น `apps/web` หรือ `apps/api` ส่วนโฟลเดอร์อื่นให้ระบุด้วย `-w`

</details>

<details>
<summary><strong>รีวิว แก้ไข และส่งมอบ</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| คำสั่งหรือ skill | หน้าที่ | ไฟล์ที่เขียน |
|---|---|---|
| `/review` | ตรวจ dependency ก่อน จากนั้นตรวจ OWASP Top 10 ประสิทธิภาพ WCAG 2.2 AA และคุณภาพโค้ด ผลการตรวจทุกข้อมี file:line และโค้ดแก้ไข | รายงานในแชตและใน `.agents/results/result-review-<session>.md` |
| `/security` | สแกนซอร์สโค้ด skill ของเอเจนต์ และเซิร์ฟเวอร์ MCP ของคุณ (Cisco Skill and MCP Scanner; Deepsec หรือ Cloudflare `security-audit` เมื่อร้องขอ) แล้วตรวจสอบผลที่พบ ส่วน pen test จะรันเฉพาะเมื่อร้องขออย่างชัดเจน และรันกับแพลตฟอร์ม runtime ที่คุณจัดเตรียมและตรวจทานแล้วเท่านั้น เวิร์กโฟลว์กำหนดให้รายงาน engine ที่รันไม่สำเร็จว่าล้มเหลว ไม่ใช่ว่าสะอาด | `.agents/results/security/<run-id>/` |
| `/debug` | ทำให้ความผิดพลาดเกิดซ้ำ แก้ที่สาเหตุต้นตอด้วยการเปลี่ยนแปลงขั้นต่ำ เพิ่ม regression test และสแกนหารูปแบบเดียวกันในที่อื่น | การแก้ไขและเทสต์ พร้อมรายงานบัคใน `.agents/results/bugs/` |
| oma-refactor | เปลี่ยนโครงสร้างโดยไม่เปลี่ยนพฤติกรรม: เขียน characterization test ก่อน แล้วจึง refactor ทีละขั้นเล็ก ๆ | `.agents/results/refactor/` |
| `/scm` | Conventional Commits ที่แยกตามการเปลี่ยนแปลงเชิงตรรกะ รวมถึง branch, merge, rebase และ worktree | คอมมิตและ branch |

</details>

<details>
<summary><strong>เอกสารและความรู้</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| คำสั่งหรือ skill | หน้าที่ | ไฟล์ที่เขียน |
|---|---|---|
| `/deepinit` | บันทึกสิ่งที่โค้ดไม่ได้บอก เพื่อให้เอเจนต์ทำงานใน repo ที่มีอยู่ได้ถูกต้อง | `AGENTS.md` |
| `/docs` | หา reference ที่เสีย แพตช์เอกสารที่ diff ไปแตะ (เฉพาะแพตช์ที่คุณอนุมัติ) และหาคำแปลที่ล้าสมัย | `docs/generated/doc-refs.json`, เอกสารที่แพตช์แล้ว |
| `/explain` | แปลง PR, branch หรือการเปลี่ยนแปลงที่ stage ไว้เป็น walkthrough แบบ HTML พร้อมแบบทดสอบ 5 ข้อ หรือแปลงหัวข้อเป็นเอกสารอธิบายแบบภาพหน้าเดียว | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | สรุปการสนทนากับ AI ของคุณข้ามเครื่องมือในหนึ่งวันหรือช่วงเวลาหนึ่ง | `.agents/results/recap/<date>.md` |
| oma-translation | แปลให้อ่านแล้วเป็นธรรมชาติเหมือนเจ้าของภาษา โดย placeholder, โค้ด และ locale key ไม่เปลี่ยน | ข้อความที่แปลแล้ว |

</details>

<details>
<summary><strong>งานวิจัย</strong>: การค้นหา ตลาด งานวิจัยวิชาการ การเขียนเชิงวิชาการ</summary>

| Skill | หน้าที่ | ไฟล์ที่เขียน |
|---|---|---|
| oma-search | ค้นหาเอกสาร เว็บ และโค้ด พร้อมระบุว่าแหล่งใดอ่านจริงและแหล่งใดเห็นเพียงข้อความที่ตัดตอนมา | ผลลัพธ์พร้อมแหล่งอ้างอิง |
| oma-market | หา pain point เทรนด์ และคู่แข่งจากสัญญาณคอมมิวนิตี้ แล้ววิเคราะห์ด้วยกรอบ SWOT, Porter's 5 Forces และ PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | ค้นหางานวิจัยโดยอ่านไฟล์ข้อกล่าวอ้างแบบกะทัดรัด (รูปแบบ Knows ประมาณ 700 token) แทน PDF ฉบับเต็ม (ประมาณ 10K token) | `<paper>.knows.yaml` |
| oma-academic-writing | ร่างและตรวจสอบงานเขียนเชิงวิชาการตาม rubric | ไฟล์ของคุณ |

</details>

<details>
<summary><strong>คอนเทนต์และมีเดีย</strong>: <code>/video</code>, <code>/convert</code>, สไลด์, ภาพ, เสียง</summary>

| คำสั่งหรือ skill | สร้างอะไร | ไฟล์ที่เขียน |
|---|---|---|
| `/video` | วิดีโอสั้น วิดีโออธิบาย หรือเดโมเป็นไฟล์ MP4 ที่เสร็จสมบูรณ์ ผู้ให้บริการที่ต้องใช้คีย์มีทางเลือกสำรองที่ไม่ต้องใช้คีย์ | `.agents/results/videos/<run>/` พร้อม manifest |
| oma-slide | เด็ค HTML ขนาด 1920×1080 ส่งออกเป็น PDF, PNG หรือ PPTX | `.agents/results/slides/<session>/` |
| oma-image | สร้างภาพผ่าน CLI ของผู้ให้บริการที่คุณล็อกอินไว้ และเทียบกันแบบเคียงข้างได้ถ้าต้องการ | `.agents/results/images/<run>/` |
| oma-voice | แปลงข้อความเป็นเสียงและถอดเสียงบนเครื่องผ่านแอป Voicebox | `.agents/results/voice/<run>/` |
| `/convert` | แปลง PDF, HWP หรือไฟล์ Office เป็น Markdown และแปลงภาพ วิดีโอ และเสียงผ่าน ffmpeg | วางไว้ข้างไฟล์อินพุต |

ไปป์ไลน์เหล่านี้จะรายงานเมื่อไม่มีแหล่งข้อมูลหรือคีย์ของผู้ให้บริการ แทนที่จะคืนผลลัพธ์ที่บางลงอย่างเงียบๆ

</details>

<details>
<summary><strong>Hook ที่ทำงานเองโดยไม่ต้องสั่ง</strong></summary>

| Hook | หน้าที่ | วิธีปิด / ขีดจำกัด |
|---|---|---|
| เริ่มด้วยคำสำคัญ | เริ่ม `/oma-mode`, `/work` หรือ `/ultrawork` เมื่อคำขอธรรมดาเรียกชื่อเวิร์กโฟลว์นั้น | ข้ามคำถาม ประโยคที่แค่เอ่ยถึงชื่อ ข้อความที่วางมา และบล็อกโค้ด |
| Skill injector | ชี้ให้เอเจนต์ของคุณใช้ skill ที่เหมาะกับ prompt | หยุดชั่วคราวขณะที่ persistent workflow ทำงานอยู่ |
| Stop gate | ส่ง persistent workflow กลับไปทำงานต่อ ยกเว้นเมื่ออยู่ใน Orca หรือขณะที่ subagent ของมันยังทำงานอยู่ เมื่อใช้ `oma goal set --gate test` จะอนุญาตให้หยุดเมื่อสคริปต์นั้นจบด้วย exit code 0 ภายใน 25 วินาที | พูดว่า "workflow done" นอกจากนี้ยังปลดเองหลังบล็อกครบ 5 ครั้งโดยไม่มีข้อความจากคุณ |
| Refactor guard | ตอนหยุด จะชี้ไฟล์ที่แก้ไขซึ่งยาวเกิน 500 บรรทัดให้ `refactor-engineer` | ต้องเปิดเอง: `refactor_guard.enabled` |
| Role guard | ใน Claude Code และ Codex กันไม่ให้บทบาทที่มีหน้าที่แค่รีวิวหรือค้นคว้าแก้ไขโปรเจกต์ และกันไม่ให้ทุกบทบาทแก้ไข `.agents/` | `role_guard.enabled: false` ทั้งนี้มองไม่เห็นการแก้ไขผ่าน shell |
| Secret guard | บล็อก `git add` ของ `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` และไฟล์ทำนองเดียวกัน | เติม `OMA_SCM_ALLOW_SECRETS=1` หน้าคำสั่งนั้นเพียงคำสั่งเดียว |
| Code-search guard | บล็อกการค้นหาแบบ recursive ของเครื่องมือเนทีฟในโปรเจกต์ เพื่อให้เอเจนต์ใช้ `oma-code`, Serena หรือ Gortex คำสั่งที่ทำงานอื่นด้วยจะยังคงรันได้พร้อมคำแนะนำ | `providers.code_intelligence_guard: off` |
| Test filter | เก็บเฉพาะความล้มเหลวและสรุปจากเอาต์พุตของเทสต์ เพื่อใช้ token น้อยลง | `OMA_TEST_FILTER=0` |
| Session memory | เมื่อคุณสลับหรือกลับมาทำเซสชันต่อ (หรือหลัง compaction) จะฉีด event ล่าสุดของเซสชันที่ทำงานอยู่กลับเข้าไปพร้อมสิ่งที่ AgentMemory เรียกคืนได้ | ตั้ง memory provider เป็น `none` หรือ `OMA_NO_AGENTMEMORY=1` เพื่อปิดการเรียกคืน ส่วน snapshot ของ event บนเครื่องยังคงอยู่ |

`oma hook probe` ตรวจว่า prompt hook ของ oma รับ hook input ของแต่ละ runtime ได้ (ไม่ได้เปิด runtime ขึ้นมาจริง) ส่วน runtime ไหนเชื่อม hook อะไรบ้าง ดูได้ที่ [ความแตกต่างของโฮสต์](#host-differences)

</details>

<details>
<summary><strong>เอเจนต์แบบขนานและเซสชัน</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` รันบทบาทบน Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi หรือ Qwen Code พร้อม `--isolation worktree` และ `--fallback-vendors` เป้าหมาย dispatch เหล่านี้เป็นส่วนหนึ่งของการเชื่อมต่อในตัวติดตั้ง
- `oma run worktrees` ให้แต่ละงานในแผนมีโฟลเดอร์ของตัวเอง ส่วน `oma run merge` จะถามคุณก่อน แล้ว commit และ merge งานที่เสร็จแล้ว จากนั้นรันการตรวจสอบของแผนกับผลลัพธ์ที่รวมแล้ว
- เพิ่ม `--read-only` สำหรับการรีวิว: เอเจนต์จะไม่แก้ไขไฟล์ใด ๆ และคำตอบจะถูกบันทึกเป็นรายงาน Claude Code, Codex, Grok และ Qwen Code เริ่มรันแบบเดียวกับ `oma agent review` ส่วน Pi เริ่มรันโดยไม่มี `edit`, `write`, `bash` และ `powershell` CLI อื่นต้องระบุ `read_only_flag` ให้ชัด ถ้าไม่มี ค่าว่าง หรือเป็น flag ที่รู้ว่าขัดแย้งกัน การ dispatch จะหยุด flag ที่กำหนดเองต้องประกาศว่ารองรับใน CLI หรือ wrapper ของคุณ การตัดเครื่องมือของ Pi ไม่ได้จำกัด extension หรือเครื่องมือ MCP อื่นตามอำเภอใจ และ OMA ไม่ได้เพิ่ม sandbox ของระบบปฏิบัติการ
- `oma state list --all-projects` และ `oma state get <sid>`: เซสชันและทุก event ที่บันทึกไว้
- `oma stats get` (ตัวชี้วัดประสิทธิภาพการทำงาน), `oma retro` (retrospective จาก git), `oma recap --window 7d` (สิ่งที่คุณทำข้ามเครื่องมือ AI)
- `oma visualize --affected <paths>`: skill, เวิร์กโฟลว์, เอเจนต์ และการตรวจใดบ้างที่ขึ้นอยู่กับไฟล์ `.agents/` ที่คุณแก้

</details>

<details>
<summary><strong>Code intelligence, memory และ MCP</strong></summary>

| ช่อง | ค่าเริ่มต้น | ทางเลือก |
|---|---|---|
| Docs | Context7 | — |
| ค้นหาเว็บ | การค้นหาเนทีฟของ runtime | Brave Search |
| Code intelligence | `oma-code` | Serena, Gortex (ทดลอง) |
| Semantic memory | AgentMemory | Honcho (ทดลอง), none |
| Browser MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` เป็นโปรแกรมของ OMA เองสำหรับคำถามเกี่ยวกับโค้ด ค้นหาได้ในทุกไฟล์ และหาสัญลักษณ์ นิยาม ตำแหน่งที่ใช้งาน และข้อผิดพลาดใน TypeScript, JavaScript, Python และ Dart ในโฮสต์ที่รองรับ เอเจนต์จะรู้หลังการแก้ไขแต่ละครั้งและหลังคำสั่งเชลล์แต่ละครั้งด้วยว่าข้อผิดพลาดใดเป็นของใหม่ แต่ละคำถามจะเริ่มสิ่งที่ต้องใช้แล้วปิดลงเมื่อตอบเสร็จ จึงไม่มีอะไรทำงานค้างอยู่ การเลือก provider แยกจาก runtime ของเอเจนต์ ความสามารถจะแตกต่างกันไปตาม provider และโฮสต์

จากคำถามใหม่ 883 ข้อเกี่ยวกับโค้ด TypeScript, Python และ Dart, `oma-code 0.3.1` ตอบถูก 874 ข้อ, Serena 869 ข้อ และ Gortex 677 จาก 853 ข้อที่รองรับ `oma-code` นำใน TypeScript และ JavaScript ส่วน Serena นำใน Dart และเมื่อนับน้ำหนักแต่ละประเภทตามความถี่ที่เอเจนต์ถามจริง เมื่อรวมทุกประเภทความต่างระหว่างทั้งสองอาจเป็นเรื่องบังเอิญ เราเขียนคำถามเองทั้งหมด ดูตัวเลขทั้งหมดและจุดที่ไม่เป็นธรรมได้ที่ [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code)

เอเจนต์ประสานงานกันผ่านไฟล์ธรรมดาใน `.agents/state/` โดยไม่พึ่งบริการภายนอก รายละเอียด: [ผู้ให้บริการความสามารถ (Capability Providers)](./capability-providers.md)

</details>

<details>
<summary><strong>ดีขึ้นเรื่อยๆ ตามเวลา</strong></summary>

- `oma skill eval` วัดว่า skill ช่วยยกระดับผลได้แค่ไหนเทียบกับ baseline บนงานที่กันไว้ ([คู่มือ skill-eval](../web/docs/guide/skill-eval.md))
- `oma emit` ส่งออกซอร์ส `.agents/` เป็นแพ็กเกจ Agent Skills, แพ็กเกจ Agent Plugins, Claude Code plugin marketplace หรือ `AGENTS.md`

</details>

<details>
<summary><strong>คอนฟิกและราวกันความปลอดภัย</strong></summary>

- `.agents/oma-config.yaml` ไฟล์เดียวที่ผู้ใช้เป็นเจ้าของจะคงอยู่หลังการอัปเดต (มีเพียง `oma update --force` ที่รีเซ็ตมัน) และวาง overlay ส่วนตัวแบบ `.local.yaml` ซ้อนไว้ด้านบนได้ `language` กำหนดภาษาที่ใช้ตอบกลับ
- กฎของโปรเจกต์ (backend, commit, database, debug, design และอื่นๆ) โหลดเป็นกฎเนทีฟใน Claude Code และ Cursor และถูกจัดทำดัชนีไว้ในบล็อก `AGENTS.md` ที่ oma จัดการ ซึ่งเขียนไว้สำหรับ Codex, Qwen Code และ Pi
- การอัปเดตจะเก็บข้อมูลสำรองของคอนฟิกและการ migration ไว้ใน `.agents/backup/` ส่วน skill และเวิร์กโฟลว์ที่มาพร้อมแพ็กเกจจะถูกแทนที่ในตำแหน่งเดิม ดังนั้นให้เก็บการแก้ไขในเครื่องไว้นอกไฟล์เหล่านั้น `oma uninstall --dry-run` แสดงสิ่งที่จะถูกลบ ส่วน `first-fluke/oma-update-action@v1` รัน `oma update` ใน CI และเปิด PR

</details>

<details>
<summary><strong>สกิลทั้งหมด</strong></summary>

| สกิล | ทำอะไร |
|---|---|
| **oma-academic-writing** | ร่าง แก้ไข และตรวจสอบงานเขียนเชิงวิชาการ |
| **oma-architecture** | ชั่งน้ำหนัก tradeoffs ด้านสถาปัตยกรรมและกำหนดขอบเขตโมดูล พร้อมวิเคราะห์ด้วย ADR/ATAM/CBAM |
| **oma-backend** | สร้าง API ระบบยืนยันตัวตน และการเข้าถึงข้อมูลด้วย Python, Node.js หรือ Rust |
| **oma-brainstorm** | สำรวจไอเดียร่วมกับคุณก่อนตัดสินใจลงมือสร้างจริง |
| **oma-db** | ออกแบบ schema, migration, index และ vector store |
| **oma-debug** | ค้นหาสาเหตุต้นตอ แก้บัก และเขียน regression test |
| **oma-design** | สร้าง design system พร้อม token, accessibility และ responsive layout |
| **oma-dev-workflow** | ทำให้ CI/CD, release และงานใน monorepo เป็นอัตโนมัติ |
| **oma-docs** | ตรวจหาการอ้างอิงที่เสียในเอกสาร ซิงก์เอกสารให้ตรงกับการเปลี่ยนแปลงโค้ด และแจ้ง translation drift |
| **oma-explanation** | แปลง diff, PR, branch หรือหัวข้อเป็นเอกสารอธิบาย HTML ในไฟล์เดียว พร้อมแบบทดสอบสำหรับการเปลี่ยนแปลงโค้ด |
| **oma-frontend** | สร้าง UI ด้วย React/Next.js หรือ Angular |
| **oma-hwp** | อ่านไฟล์ HWP, HWPX, HWPML, Word, Excel และ PowerPoint เป็น Markdown |
| **oma-image** | สร้างภาพและภาพแปรผันจากภาพอ้างอิง แก้จุดเดียวในภาพ และเปรียบเทียบผู้ให้บริการ AI แบบเคียงข้างกันได้ |
| **oma-market** | วิจัยตลาดจากสัญญาณในคอมมิวนิตี้ และวิเคราะห์ด้วยกรอบ SWOT, 5F และ PESTEL |
| **oma-mobile** | สร้างแอปมือถือด้วย Flutter, React Native หรือ Swift แบบเนทีฟ |
| **oma-observability** | จัดเส้นทางงานด้าน observability ครอบคลุม metrics, logs, traces, SLO และ incident forensics |
| **oma-orchestration** | รันเอเจนต์หลายตัวแบบ parallel ผ่าน CLI |
| **oma-pdf** | แปลงไฟล์ PDF ให้เป็น Markdown |
| **oma-pm** | วางแผนงาน แตกย่อย requirements และกำหนด API contracts |
| **oma-qa** | รีวิวการเปลี่ยนแปลงด้านความถูกต้อง ความปลอดภัยตาม OWASP ประสิทธิภาพ และ accessibility |
| **oma-recap** | สรุปประวัติการสนทนาของคุณเป็นสรุปงานแยกตามธีม |
| **oma-refactor** | รีแฟกเตอร์โค้ดโดยไม่เปลี่ยนพฤติกรรม ด้วยการเลือก hotspot, characterization test และขั้นตอนเล็ก ๆ ที่มีเฉพาะการ refactor |
| **oma-scholar** | ค้นหาวรรณกรรมเชิงวิชาการ และสร้าง Knows paper sidecar สำหรับข้อกล่าวอ้าง หลักฐาน และ peer review |
| **oma-scm** | จัดการ branch, merge, worktree และ Conventional Commits |
| **oma-search** | ส่งแต่ละคำค้นไปยังแหล่งที่เหมาะที่สุด และรายงานว่าผลลัพธ์แต่ละรายการมาจากไหนและได้อ่านจริงหรือไม่ |
| **oma-security** | สแกนซอร์สโค้ด สกิลของเอเจนต์ และส่วนประกอบ MCP แล้วตรวจสอบผลที่พบ ส่วน pen test จะรันเฉพาะบนแพลตฟอร์มที่ผู้ใช้จัดเตรียมและตรวจทานแล้วเท่านั้น |
| **oma-skill-creation** | เขียนและตรวจสอบ OMA skill ใหม่ |
| **oma-slide** | สร้าง HTML presentation deck และส่งออกเป็น PDF/PNG/PPTX |
| **oma-tf-infra** | จัดเตรียม multi-cloud infrastructure ด้วย Terraform |
| **oma-translation** | แปลให้อ่านแล้วเหมือนเจ้าของภาษาเขียนเอง |
| **oma-unslop** | ตรวจและปรับข้อความบนหน้าจอผลิตภัณฑ์และหน้าแลนดิ้งให้กระชับ |
| **oma-video** | สร้างวิดีโอสั้น วิดีโออธิบาย และวิดีโอเดโมผ่านไปป์ไลน์ HyperFrames ที่ใช้ได้แม้ไม่มีคีย์ |
| **oma-voice** | สร้างเสียงพากย์และถอดเสียงบนอุปกรณ์ |

</details>

<a id="works-with"></a>
## ใช้งานร่วมกับ

เป้าหมายของตัวติดตั้ง: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode และ ZCode runtime ที่คุณข้ามไปสามารถเชื่อมต่อภายหลังได้ด้วย `oma link <vendor>` แต่ละ runtime มี hook ให้ใช้ต่างกัน ดูเมทริกซ์ฉบับเต็มได้ที่ [เอเจนต์ที่รองรับ](./SUPPORTED_AGENTS.md)

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) เพิ่มแผงด้านข้าง (sidebar) และแอ็กชันใน command palette (Orca 1.4.197 ขึ้นไป โดยเปิดใช้ปลั๊กอินแบบทดลอง)
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) เชื่อมการตรวจสอบของ OMA ผ่านปลั๊กอิน Cordis ต้องมี `oma` อยู่ใน `PATH`

<details>
<summary>โลโก้ runtime (เป้าหมายของตัวติดตั้ง พร้อม Amp และ DeepSeek Harness)</summary>

เนทีฟ = oma เขียนไฟล์คอนฟิกของ runtime นั้นเอง ส่วนอะแดปเตอร์ = oma เพิ่ม shim ของ hook หรือเอเจนต์ให้ด้วย Amp อ่าน `.agents/skills/` ได้เอง และไม่ใช่เป้าหมายของตัวติดตั้ง

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>เนทีฟ + อะแดปเตอร์</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>เนทีฟ + อะแดปเตอร์</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>SSOT เนทีฟ</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>เนทีฟ + อะแดปเตอร์</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>dispatch เนทีฟ</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>เข้ากันได้แบบเนทีฟ</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>เข้ากันได้แบบเนทีฟ</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>อ่าน .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>เนทีฟ + อะแดปเตอร์</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>hooks เนทีฟ</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>hooks + agents เนทีฟ</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& อื่นๆ</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>ความแตกต่างของโฮสต์: runtime ไหนได้การตรวจจับคำสำคัญและ Stop gate</summary>

| Runtime | การตรวจจับคำสำคัญ | Stop gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | ได้ | ได้ |
| Cursor | ได้ | ได้ (กลับเข้ามาเป็นข้อความ follow-up) |
| Antigravity | ได้ | ได้ (รัน handler ผ่าน bun ไม่ใช่ผ่าน wrapper `oma`) |
| OpenCode, Pi | ได้ | best-effort (Pi ต้องใช้บิลด์ที่มี `agent_settled`) |
| Kiro | ได้ | ไม่ได้: Kiro ไม่สนใจเอาต์พุตของ Stop hook |
| CommandCode | ไม่มี prompt hook | ได้ |
| GitHub Copilot | บางส่วน: Copilot ทิ้งข้อความจาก prompt hook | ได้ |
| Hermes, ZCode | ไม่มี hook | ไม่มี hook |

</details>

<a id="per-agent-models"></a>
<details>
<summary>โมเดลต่อเอเจนต์</summary>

`model_preset` ใน `.agents/oma-config.yaml` เลือกว่าแต่ละบทบาทของเอเจนต์จะใช้โมเดลไหน ค่าเริ่มต้นคือ `auto` ซึ่งจะใช้การตั้งค่าเอเจนต์และโมเดลของ runtime ที่กำลังรันอยู่

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` ใช้ Claude สำหรับ architecture, QA, PM และ docs และใช้ Codex `gpt-6.1-terra` สำหรับบทบาทที่ลงมือ implement จึงต้องมีทั้ง Claude Code และ Codex CLI
- `free` ส่งผ่าน gateway ของ FreeLLMAPI และต้องมี `FREELLM_API_KEY` พร้อมเซิร์ฟเวอร์ที่รันอยู่
- `kiro` ไม่มีในเมนูของตัวติดตั้ง ให้ตั้งค่าในไฟล์คอนฟิก
- `oma doctor --profile` แสดงโมเดลที่ resolve แล้วของแต่ละบทบาท
- คู่มือฉบับเต็ม: [โมเดลต่อเอเจนต์](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

<a id="faq"></a>
## คำถามที่พบบ่อย

<details>
<summary><strong>ต้องใช้ทุก skill ไหม?</strong></summary>

ไม่จำเป็น ดู [Preset ของ skill](#install) ส่วน `All` เป็นค่าเริ่มต้นที่ปลอดภัย

</details>

<details>
<summary><strong>จะรู้ได้อย่างไรว่ามันทำงานอยู่?</strong></summary>

`oma doctor` แสดง skill ที่ติดตั้งแล้ว และเตือนเมื่อ hook หา `oma` ไม่เจอ ระหว่าง persistent workflow `oma state list` จะแสดงเซสชันที่ทำงานอยู่ และ `oma state get <sid>` จะแสดง event ของ gate ในเซสชันนั้น นอกจากนี้ยังเตือนเมื่อ CLI เก่ากว่าแอสเซ็ตของโปรเจกต์

</details>

<details>
<summary><strong>ใช้ token มากขึ้นไหม?</strong></summary>

โดยปกติใช่ skill จะโหลดเฉพาะเมื่องานต้องใช้ แต่เวิร์กโฟลว์แบบหลายเอเจนต์และการรีวิวด้วยคอนเท็กซ์ใหม่ใช้มากกว่า ใน[การทดลองด้วย prompt เดียว](../benchmarks/README.md) บิลด์ด้วย oma หนึ่งครั้งมีค่าใช้จ่ายเป็น 1.7 ถึง 3.5 เท่าของ Claude Code แบบปกติ

</details>

<details>
<summary><strong>Stop hook บล็อกไม่หยุด จะออกได้อย่างไร?</strong></summary>

ส่ง "stop", "cancel" หรือ "workflow done" เป็นข้อความทั้งข้อความ (ใช้ภาษาอื่นที่รองรับก็ได้) หรือลบ `.agents/state/<workflow>-state-<sid>.json` ถ้าไม่ทำทั้งสองอย่าง มันจะปลดเองหลังบล็อกครบ 5 ครั้งโดยไม่มีข้อความจากคุณ และบันทึกว่าเวิร์กโฟลว์ล้มเหลว

</details>

<details>
<summary><strong>อัปเดตหรือถอนการติดตั้งอย่างไร?</strong></summary>

`oma update` รีเฟรช skill, เวิร์กโฟลว์ และ hook โดยเก็บคอนฟิกของคุณไว้ (`--with-new-skills` เพิ่ม skill ใหม่ในรีลีสนั้น ส่วน `oma update mcp` ให้เลือก browser MCP ใหม่) `oma uninstall --dry-run` แสดงสิ่งที่จะถูกลบ ส่วน `oma uninstall` จะลบสิ่งเหล่านั้นโดยเก็บ `oma-config.yaml`, `mcp.json` และ skill ที่คุณเขียนเองไว้ วิธีแก้ปัญหาอื่นๆ: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/)

</details>

<details>
<summary><strong>oh-my-agent ปล่อยอะไรไว้ให้โมเดลจัดการ?</strong></summary>

การวางแผนและการเลือกขั้นถัดไปยังเป็นหน้าที่ของโมเดลในเอเจนต์ของคุณ oma ไม่มี workflow graph แบบตายตัว สิ่งที่ oma บังคับใช้นอกโมเดล ได้แก่ guardrail ของเครื่องมือ (secret guard และ search guard), งบประมาณ, ขีดจำกัดของการ retry และการหยุด, event log และเมื่อคุณตั้ง gate ไว้ ก็คือการหยุดที่ต้องรอให้การตรวจของคุณเองผ่านก่อน

</details>

## เรียนรู้เพิ่มเติม

- **[เว็บไซต์เอกสาร](https://first-fluke.github.io/oh-my-agent/)**: คู่มือ บทเรียน และการอ้างอิง CLI เริ่มจาก [Quick Start](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) และ [Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/)
- **[ทำไมต้อง oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: ควรเลือกใช้เมื่อไรและต้องแลกกับอะไร
- **[รายงานเบนช์มาร์ก](../benchmarks/README.md)**: บิลด์ทดลองด้วย oma, Claude Code แบบปกติ, superpowers, ECC และ oh-my-claudecode บน prompt เดียว พร้อมวิธีการวัดผล คะแนน ภาพหน้าจอ และข้อควรระวัง
- **[เอเจนต์ที่รองรับ](./SUPPORTED_AGENTS.md)**: เมทริกซ์การรองรับแยกตาม runtime
- **[รายละเอียดสเปก (Docs)](./AGENTS_SPEC.md)**: สเปกทางเทคนิคและสถาปัตยกรรม
- **[ผู้ให้บริการความสามารถ (Capability Providers)](./capability-providers.md)**: `oma-code` และ Serena รวมถึงการตั้งค่า การกำหนดเส้นทาง และข้อจำกัดของ Gortex และ Honcho ซึ่งยังอยู่ในขั้นทดลอง

> ให้ดาวโปรเจกต์นี้บน GitHub:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> เทมเพลตเริ่มต้น: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## ประวัติการติดดาว (Star History)

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## เอกสารอ้างอิง

<details>
<summary>งานวิจัยที่โปรเจกต์นี้ต่อยอด (6 บทความ)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## License

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
