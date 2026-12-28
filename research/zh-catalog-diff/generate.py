#!/usr/bin/env python3
"""Generate findings.md and findings.json from primary sources (read-only)."""
import json, re, os, collections

ROOT = "/tmp/opencode/research-zh-catalog-diff"
DESKTOP = "/home/nick/workspace/rustmusic-desktop/ui/translations"
I18N = os.path.join(ROOT, "frontend/src/lib/i18n")
OUT = os.path.join(ROOT, "research/zh-catalog-diff")

def flatten(tree, prefix="", out=None):
    if out is None: out = {}
    for k, v in tree.items():
        p = f"{prefix}.{k}" if prefix else k
        if isinstance(v, dict): flatten(v, p, out)
        elif isinstance(v, str): out[p] = v
    return out

def load_json(path):
    with open(path, encoding="utf-8") as f: return flatten(json.load(f))

den, dzh = load_json(os.path.join(DESKTOP, "en.json")), load_json(os.path.join(DESKTOP, "zh.json"))
sen, sfr = load_json(os.path.join(I18N, "locales/en.json")), load_json(os.path.join(I18N, "locales/fr.json"))

def parse_ts(path):
    text = open(path, encoding="utf-8").read()
    pat = re.compile(r'^\s{4}("?)(fr|en|es|de|it|ru)\1:\s*\{\s*$', re.M)
    matches = list(pat.finditer(text))
    kv = re.compile(r'^\s{12}("?)([A-Za-z0-9_.\-]+)\1:\s*"((?:[^"\\]|\\.)*)",?\s*$', re.M)
    blocks = {}
    for i, m in enumerate(matches):
        end = matches[i+1].start() if i+1 < len(matches) else len(text)
        blocks[m.group(2)] = {km.group(2): json.loads('"' + km.group(3) + '"') for km in kv.finditer(text[m.end():end])}
    return blocks

tsfiles = [("serverStrings.ts", "server"), ("ui.ts", "ui"), ("messages.ts", "msg"), ("errors.ts", "errors")]
ts = {fn: parse_ts(os.path.join(I18N, fn)) for fn, _ in tsfiles}

shared = sorted(set(den) & set(sen))
divergent = [(k, den[k], sen[k], dzh[k]) for k in shared if den[k] != sen[k]]
server_only = sorted(set(sen) - set(den))
desktop_only = sorted(set(den) - set(sen))
ph = lambda s: sorted(re.findall(r"\{(\w+)\}", s))
ph_shared_en = [(k, den[k], sen[k], dzh[k]) for k in shared if ph(den[k]) != ph(sen[k])]
ph_shared_zh = [(k, den[k], dzh[k]) for k in shared if ph(den[k]) != ph(dzh[k])]
forms_shared = [k for k in shared if re.search(r"_(one|few|many|other|zero)$", k)]
forms_server = [k for k in sen if re.search(r"_(one|few|many|other|zero)$", k)]
forms_desktop = [k for k in den if re.search(r"_(one|few|many|other|zero)$", k)]

def esc(s):
    return s.replace("\\", "\\\\").replace("|", "\\|").replace("\n", "\\n").replace("\r", "")

def md(s):
    return "`" + esc(s) + "`"

lines = []
A = lines.append
A("# 桌面与服务端字典差异及中文可复用范围清点 — Findings")
A("")
A("Role: `wayfinder:research` · Ticket: `.scratch/zh-i18n/issues/01-zh-catalog-diff.md` · Branch: `research/zh-catalog-diff`")
A("")
A("## 0. 数据来源与方法（primary sources）")
A("")
A("- 桌面：`rustmusic-desktop/ui/translations/en.json`、`zh.json`（3501 个叶子字符串键，键集完全一致）。")
A("- 服务端 JSON：`frontend/src/lib/i18n/locales/en.json`、`fr.json`（2769 个叶子字符串键，6 种语言键集一致）。")
A("- 服务端 TS：`frontend/src/lib/i18n/serverStrings.ts`、`ui.ts`、`messages.ts`、`errors.ts`（各 6 个语言块，fr/en/es/de/it 键数一致，ru 多 4 条复数形式）。")
A("- 规则/约束：`frontend/src/lib/i18n/catalogs.test.ts`、`i18n.ts`、`plural.ts`、`plural.test.ts`、`errors.test.ts`。")
A("- 键路径为点分扁平路径（与 `catalogs.test.ts:flatten` 一致）；占位符为 `/\\{(\\w+)\\}/g` 去除 `n` 后排序比较（`catalogs.test.ts:24`）。")
A("- 总计：共有键 2394；桌面独有 1107；服务端独有 JSON 375；TS 字典 724（265 + 167 + 175 + 117）。")
A("")
A("## 1. 共有键中英文原文不一致的 21 条")
A("")
A("| # | 键路径 | 桌面 en.json | 服务端 en.json | 桌面 zh.json |")
A("| --- | --- | --- | --- | --- |")
for i, (k, de, se, dz) in enumerate(divergent, 1):
    A(f"| {i} | {md(k)} | {md(de)} | {md(se)} | {md(dz)} |")
A("")
A("## 2. 共有键的占位符与复数形态")
A("")
A(f"- 桌面 en 与服务端 en 占位符不一致：**{len(ph_shared_en)} 条**（仅 `genres_view.picked_one`；桌面 `{{n}} picked` 含 `{{n}}`，服务端 `1 selected` 无占位符且字面含 1；桌面中文 `已选 {{n}} 个` 与桌面英文一致）。")
for k, de, se, dz in ph_shared_en:
    A(f"  - {md(k)}: desktop en={md(de)} / server en={md(se)} / desktop zh={md(dz)}")
A(f"- 桌面 en 与桌面 zh 占位符不一致：**{len(ph_shared_zh)} 条**（共有键中文可直接复用，占位符零漂移）。")
A(f"- 共有键中带复数/形态后缀的键：**{len(forms_shared)} 条**（`_one` 54、`_many` 5、`_other` 1；分属 54 个词干，其中 6 个词干同时具有 `_one` 与 `_many`/`_other`：`settings.modified`、`tags.changed`、`workshop.{{change,file,issue,track}}`；其余 48 个仅 `_one`，其复数形式键名不遵循同词干后缀，如 `home.tracks_n`、`filters.n_tracks`）。这些键中除 `genres_view.picked_one` 外，desktop en 与 server en 原文一致，可直接复用 zh。")
A(f"- 服务端 en.json 全部形态键：{len(forms_server)}（`_one` 81、`_many` 5、`_other` 1）；桌面 en.json：{len(forms_desktop)}（`_one` 87、`_many` 10、`_other` 1）。")
A("- 特殊形态键：`settings.modified_one` / `settings.modified_many`（`$tc(..., \"settings.modified_one\", \"settings.modified_many\", {}, true)`，0 也用 one，桌面中文两者同值 `已更改`）；`tags.changed_one` / `tags.changed_other`（服务端用 `_other` 而非 `_n`）；`workshop.{change,file,issue,track}_one` / `_many`（非 `_n`）；`genres_view.picked_one` / `_n`（见上，占位符特殊）。")
A("- 共有键完整形态清单（60 条）：")
for k in forms_shared:
    A(f"  - {md(k)} | desktop en={md(den[k])} | server en={md(sen[k])} | desktop zh={md(dzh[k])}")
A("")
A("## 3. 桌面独有 1107 键的分组分布（69 个顶层组）")
A("")
A("这些键在 `frontend/src/lib/i18n/locales/en.json` 中不存在，属于桌面客户端专属范畴（服务器/账户/安装/邮件/系统托盘/更新器等），无需反向移植到服务端。")
A("")
A("| 顶层组 | 键数 |")
A("| --- | --- |")
g = collections.Counter(k.split(".")[0] for k in desktop_only)
for name, c in sorted(g.items(), key=lambda x: (-x[1], x[0])):
    A(f"| {name} | {c} |")
A(f"| **合计** | **{sum(g.values())}** |")
A("")
A("## 4. 服务端独有键完整清单与文案来源")
A("")
A("### 4.0 权威语言说明")
A("")
A("- **6 个 JSON 目录（locales/*.json）：`en.json` 为键集与占位符权威**（`catalogs.test.ts:33` 强制所有非 en 语言包含 en 的全部键；`:24` 按 en 占位符校验 ru；`:43-48` 校验 ru 占位符与非空）。`fr.json` 是默认界面语言；每种语言都已有全部 2769 条。新增 `zh.json` 时直接按 en.json 键集补齐（含 375 条服务端独有键 + 2394 条共有键），语种源文本以 en.json 为主、fr.json 作语义参照。")
A("- **4 个 TS 字典：`fr` 块为键集权威**（`catalogs.test.ts:54-62` 用 `catalog.fr[name]` 作为基准键集校验其他语言；键名即法语短语 slug）。`en` 块与 `fr` 块键集完全相同（724 vs 724）、占位符集合逐个相同（0 不一致），但正文 704/724 条不同（`serverStrings` 263/265、`ui` 160/167、`messages` 164/175、`errors` 117/117 与 fr 文本不同）。中文补译以 **fr 文案为源**，en 文案作对照。")
A("- TS 键与服务端 JSON 键命名空间不重叠（`server.*`/`ui.*`/`msg.*`/`errors.*` vs JSON 顶层组，交集 0）；与桌面 en.json 有 4 个完整键路径重合，均在 `errors.*`：")
A("  - `errors.folder_not_found`（桌面 en `The new folder can't be found.` / zh `找不到新文件夹。`；服务端 fr `Dossier introuvable.` / en `Folder not found.`）")
A("  - `errors.image_not_found`（桌面 en `The image can't be found.` / zh `找不到图片。`；服务端 fr `Image introuvable.` / en `Image not found.`）")
A("  - `errors.playlist_not_found`（桌面 en `This playlist no longer exists.` / zh `此播放列表已不存在。`；服务端 fr `Playlist introuvable.` / en `Playlist not found.`）")
A("  - `errors.radios_disabled`（桌面 en `Radios are turned off in Settings.` / zh `电台已在设置中关闭。`；服务端 fr `Les radios sont désactivées.` / en `Radios are disabled.`）")
A("- 所有 375 条服务端独有 JSON 键均不在桌面 en.json / zh.json 中（桌面 en/zh 键集相同），须新译；其余 2394 条共有键可复用桌面 zh.json（其中 21 条英文分歧见第 1 节需定稿）。")
A("")
A("### 4.1 服务端独有 JSON 键（375 条，按顶层组，源文本 = locales/en.json）")
A("")
gso = collections.Counter(k.split(".")[0] for k in server_only)
A("| 顶层组 | 键数 |")
A("| --- | --- |")
for name, c in sorted(gso.items(), key=lambda x: (-x[1], x[0])): A(f"| {name} | {c} |")
A(f"| **合计** | **{len(server_only)}** |")
A("")
bygroup = collections.defaultdict(list)
for k in server_only: bygroup[k.split(".")[0]].append(k)
for group in sorted(bygroup):
    A(f"#### `{group}` ({len(bygroup[group])})")
    A("")
    A("| 键 | en.json 原文 |")
    A("| --- | --- |")
    for k in bygroup[group]: A(f"| {md(k)} | {md(sen[k])} |")
    A("")
A("### 4.2 TS 字典键（724 条，源文本 = 各文件 `fr` 块）")
A("")
for fn, ns in tsfiles:
    fr, en = ts[fn]["fr"], ts[fn]["en"]
    A(f"#### `{fn}` → `{ns}.*` ({len(fr)} 条键；en 块同键集；ru 块 {len(ts[fn]['ru'])} 条)")
    A("")
    A("| 键（完整路径） | fr 原文（权威） | en 对照 |")
    A("| --- | --- | --- |")
    for k in sorted(fr): A(f"| {md(ns + '.' + k)} | {md(fr[k])} | {md(en[k])} |")
    A("")
A("## 5. 复数规则、`$tc` 与动态拼接键")
A("")
A("### 5.1 `plural.ts` 精确规则")
A("")
A("- `WITH_FORMS = new Set([\"ru\"])`：只有 `ru` 使用 `_one`/`_few`/`_many`；**`zh` 不在集合内**，走简单分支。")
A("- `pluralKey(lang, n, one, other, has, zeroIsOne = false)`：")
A("  - 非 `ru`：`n === 1 || (zeroIsOne && n === 0) ? one : other`（即 `0` 除 `zeroIsOne=true` 外取 other；中文与现有 5 种语言一致，`_one` 仅用于 1，`_one` 与 `_n` 可同值）。")
A("  - `ru`：`n === 1 && one !== other` 直接返回 `one`；否则按 `new Intl.PluralRules(lang).select(n)` 得 `one`/`few`/`many`，若 `${other}_${kind}` 存在则返回它；`kind==='one'` 时退回 `one`；其余返回 `other`。")
A("- `tc` (`i18n.ts:118-123`)：`$tc(n, one, other, params = {}, zeroIsOne = false)` → `$t(pluralKey(...), { n: n.toLocaleString($lang), ...params })`；`has` 由 `hasOwn` 检查当前语言（含 4 个 TS 字典与当前 JSON，不回退 fr）；`{n}` 默认填 `n.toLocaleString($lang)`，显式传入的 `params.n` 覆盖（常见 `formatNumber(n)`）。")
A("- `$t` 查找顺序 (`i18n.ts:92-106`)：`SERVER_STRINGS[$lang]` → `UI_STRINGS[$lang]` → `MESSAGE_STRINGS[$lang]` → `ERROR_STRINGS[$lang]` → `UI_STRINGS.fr` → `MESSAGE_STRINGS.fr` → `ERROR_STRINGS.fr` → `$dictionaries[$lang]` → `SERVER_STRINGS.fr` → `$dictionaries.fr` → 原键名；随后替换 `/\\{(\\w+)\\}/g` 中 `name in params` 的占位符。")
A("- 测试约束：`catalogs.test.ts:38-48` 仅允许 ru 多出 `_(one|few|many)` 键；`zh` 不得新增任何 en.json 之外的键，且所有字符串非空、占位符与 en 一致（除 `{n}`）。`errors.test.ts` 校验 117 个错误码覆盖。")
A("")
A("### 5.2 `$tc` 用法要点")
A("")
A("- 约 100+ 处调用，多为 `$tc(n, \"<group>.<stem>_one\", \"<group>.<stem>_n\"[, params[, zeroIsOne]])`；命名后缀混用 `_n` / `_many` / `_other` / `count`（如 `filters.n_tracks_one`/`filters.n_tracks`、`settings.modified_one`/`settings.modified_many`、`tags.changed_one`/`tags.changed_other`、`mini.past_one`/`mini.past_count`、`workshop.pending_file`/`workshop.pending_files`）。")
A("- `zeroIsOne=true` 的调用点：`stats/+page.svelte:240`、`library/[id]/stats/+page.svelte:187`、`library/[id]/tags/+page.svelte:113`、`account/settings/transcode-cache/+page.svelte:143`、`account/settings/+layout.svelte:150`、`player/QueueTab.svelte:81,118,145`。")
A(r"- 动态 `$tc`：`account/settings/storage/+page.svelte:39` `nb = (n, cle) => $tc(n, `${cle}_one`, `${cle}_n`)`，仅传 `settings.backup_playlists`、`settings.import_done_found`、`settings.import_done_missing`（:253-255）；`FoundPlaylistsAction.ts:21` `$tc(n, `found_playlists.${key}_one`, `found_playlists.${key}_n`, ...)`。")
A("- 特殊手动复数：`SmartPlaylistPopin.svelte:371` 直接 `new Intl.PluralRules($lang).select(compte)` 加 `$t('smart.matching_one')`（zh 的 `one` 分类为 `other`，不会走此分支）。")
A("")
A("### 5.3 动态拼接键与可枚举取值集合")
A("")
A("| 模板（源码位置） | 可枚举取值（来源：代码常量 / en.json 键） |")
A("| --- | --- |")
A("| `quality_view.tier_${k}` (`utils/quality.ts:6,21` `QualityTierKey`/`QUALITY_TIERS`；`quality/+page.svelte:32`、`quality/[tier]/+page.svelte:50`、`genres/+page.svelte:99`、`listFilters.ts:63`、`TierCards.svelte:31`) | `dsd`, `hires`, `cd`, `high`, `standard`, `unknown` → 6 键 `quality_view.tier_*`（`utils/versions.ts:39` 另硬编码 `tier_dsd`/`tier_hires`/`tier_cd`） |")
A("| `quality_view.rule_${k}` (`quality/[tier]/+page.svelte`, `quality/+page.svelte`) | 同上 6 个 tier：`cd`, `dsd`, `high`, `hires`, `standard`, `unknown` → 6 键 |")
A("| `radios.genre_${g ?? \"all\"}` (`routes/(app)/radios/+page.svelte:69,177` `GENRES`) | `all`(null), `news`, `pop`, `rock`, `jazz`, `classical`, `electronic`, `dance`, `hiphop`, `chillout`, `talk`, `oldies` → 12 键 `radios.genre_*` |")
A("| `guide.step_${e.cle}_title` / `_short` / `_desc` (`account/settings/guide/+page.svelte:29,48,82,120,123,141` `ETAPES`) | 5 步：`file`, `decode`, `dsp`, `mixer`, `dac` → `guide.step_<cle>_title`, `_short`, `_desc` 各 5 条；另有 `guide.step_mixer_bypassed`、`guide.step_mixer_desc_exclusive`（共 17 键） |")
A("| `guide.mode_${m.id}_${c}` / `_for` (`guide/+page.svelte:37,171,175,180` `MODES`) | `m.id ∈ {shared, exclusive}`；模板取 `plus`/`moins` 列表：`shared_pro1`, `shared_pro2`, `shared_con1`, `exclusive_pro1`, `exclusive_pro2`, `exclusive_con1`, `exclusive_con2`（`shared_con2` 不存在）+ `guide.mode_shared_for`, `guide.mode_exclusive_for` = 9 键 |")
A("| `guide.result_${mode}` (`guide/+page.svelte`) | `shared`, `exclusive` → 2 键 |")
A("| `glossary.${id}.name` / `.short` / `.long` (`lib/config/glossary.ts:2` `TERMES`；`Term.svelte`, `helpText.ts`, `guide/+page.svelte`) | 12 术语：`dac`, `pcm`, `sample_rate`, `bit_depth`, `dsd`, `dop`, `shared`, `exclusive`, `resampling`, `dsp`, `replay_gain`, `bit_perfect` → 36 键 + `glossary.more`；翻译内含 `[[term|label]]` 标记（`utils/helpText.ts:4` 用 `/\\[\\[([a-z_]+)\\|([^\\]]+)\\]\\]/` 解析，12 个 term id 均合法） |")
A("| `versions.policy_${p}` / `_desc` (`general/+page.svelte:119` 等) | `best`, `light`, `cd` → 6 键 `versions.policy_*` |")
A("| `settings.replay_gain_${rgMode}_summary` / `_advice` (`account/settings/output/+page.svelte:124,247-248`) | `rgMode = (settings.replay_gain.mode ?? 'Off').toLowerCase()` ∈ `off`, `track`, `album`, `smart` → 已有 7 键：`*_summary` 4 条（off/track/album/smart）+ `*_advice` 3 条（track/album/smart；off 不取 advice）；另有 `settings.replay_gain_mode_{off,track,album}_desc` 3 键 |")
A("| `profil.icon_${id}` | 11 个图标键：`casque`, `cassette`, `enceinte`, `etoile`, `lune`, `micro`, `note`, `onde`, `piano`, `radio`, `vinyle` |")
A("| `podcasts.genre_${g.cle}` (`podcasts/+page.svelte:148`) | 11 流派键 + `all`：`all`, `arts`, `business`, `comedy`, `education`, `history`, `news`, `science`, `society`, `sports`, `technology`, `true_crime` |")
A("| `podcasts.refresh_${v}` / `podcasts.cleanup_${v}` | refresh：`1h`, `6h`, `24h`, `never`；cleanup：`7d`, `30d`, `24h`, `never`, `now`（另各含 `_desc`） |")
A("| `lyrics.format_${f}` | `lrc`, `lyricsfile`, `both` |")
A("| `album_view.type_${k}` | `album`, `compilation`, `ep`, `single` |")
A("| `audit.severity.${...}` / `audit.kind.${...}` | severity 5：`blocked`, `coherence`, `duplicate`, `essential`, `incomplete`；kind 12：`album_year_mismatch`, `duplicate`, `duplicate_track_number`, `missing_album`, `missing_artist`, `missing_cover`, `missing_title`, `missing_track_number`, `missing_year`, `not_writable`, `track_number_gap`, `undeclared_compilation` |")
A("| `workshop.issue_${issue.key}` / `workshop.fix_${issue.action}` | issue：`album_artist`, `essential`, `featuring`, `genre`, `guessable`（+ plural `issue_one`/`issue_many`）；fix：`clean`, `fill_album_artist`, `from_path`, `online`, `tags` |")
A("| `whats_new.slides.${s.id}.title` / `.text` | 15 个 slide id × 2：`artist_split`, `composers`, `folder_covers`, `lastfm`, `m4a_tags`, `mac_polish`, `native_ui`, `playback_start`, `podcast_listening`, `podcast_preview`, `podcasts`, `radios`, `servers`, `sidebar_organize`, `sources` |")
A("| `album_split.${textKey}` | 46 键 `album_split.*`（含 `sure_*`、`unsure_*`、`hint_*`、`edited_*` 等动态小节） |")
A("| `found_playlists.${key}_one` / `_n` | 7 组：`import`, `imported`, `imported_found`, `imported_missing`, `not_imported`, `some`, `title`（各 `_one` + `_n`） |")
A("| `settings.${cle}` / `tracks_view.${palier}` / `tags.${c}` / `${kind}.{history_cleared,disabled,disabled_link,clear_history,clear_history_confirm}` | 需按调用点取值：`tracks_view` 的 `palier` 对应 `lossless`/`lossy`/`dsd`/`hires`/`standard` 等 27 键；`tags` 67 键（含 `tags.pic.*`）；`${kind}` 用于在线功能组 |")
A("")
A("注：`guide.mode_${m.id}_${c}` 的 `con2` 只出现在 `exclusive`（`shared_con2` 不存在）；`settings.replay_gain_smart_summary`/`_advice` 是 `rgMode='smart'` 对应的扁平键（即模板实际命中项）— 具体可用键以第 4 节清单为准。")
A("")
A("## 6. 后端按语言分支的用户可见字符串")
A("")
A("### 6.1 确认：`backend/src/core/dlna_server/content_directory/browse.rs:158-182` `menu_title(menu, language)`")
A("")
A("- 来源：`browse_library_root(..., &provider.language().await)`（`:67`）；`SqliteLibraryProvider::language()` 读 `settings` 表 `language`，缺省 `'fr'`（`backend/src/service/dlna/sqlite_provider.rs:68-72`）；trait 默认也返回 `'fr'`（`backend/src/core/dlna_server/library/provider.rs:149-151`，注释列 `(fr, en, es, de, it)`）。")
A("- 3 个菜单 × 5 个显式语言 + 英文兜底 `_`：")
A("  - `Menu::Artists`：`fr`=\"Artistes\", `es`=\"Artistas\", `de`=\"Künstler\", `it`=\"Artisti\", `ru`=\"Исполнители\", `_`=\"Artists\"（en 走兜底）")
A("  - `Menu::Albums`：`es`=\"Álbumes\", `de`=\"Alben\", `it`=\"Album\", `ru`=\"Альбомы\", `_`=\"Albums\"（fr/en 走兜底，法语与英文同形 `Albums`）")
A("  - `Menu::Folders`：`fr`=\"Dossiers\", `es`=\"Carpetas\", `de`=\"Ordner\", `it`=\"Cartelle\", `ru`=\"Папки\", `_`=\"Folders\"（en 走兜底）")
A("- 测试 `:515-518` 断言 `fr`/`en`/`de`/`ru` 的菜单标题。")
A("")
A("### 6.2 其他 Rust 源码中的语言分支")
A("")
A("- **唯一另一处语言分支字面量**：`backend/src/service/library/artist_portrait.rs:317-326` `music_hint(lang)`：`fr`=\"musique\", `es`=\"música\", `de`=\"Musik\", `it`=\"musica\", `ru`=\"музыка\", `_`=\"music\"。它被拼入 Wikipedia API 搜索词（`:327-331` `{query} {music_hint(lang)}`），用于消歧艺人肖像（如 \"Muse\"），**不是 UI 文案，但影响用户可见的肖像搜索结果**；`zh` 会走 `_` 默认 \"music\"（且维基语言码 `zh` 在 `artist_portrait.rs:257-261` 不会被回退到 en，会查询 `zh.wikipedia.org`）。")
A("- 除上述两处外，全库 `backend/src/**/*.rs` 未发现按语言切换的用户可见字符串分支（已扫描 `match lang|language`、`if lang ==`、`\"fr\"`/`\"en\"`/`\"ru\"` 字面量与带重音字符的源码）。")
A("- **非语言分支的相关事实（供 map 的 Not yet specified 参考，非本次问题的分支项）**：后端存在硬编码法语错误消息（如 `backend/src/service/dlna/sqlite_provider.rs:57` `\"bibliothèque non partagée\"`、控制器/服务中的法语错误码消息），按既定边界不重构，由前端 `errors.*` 117 条中文覆盖；`backend/src/service/mail/mail_service.rs` 未见按语言分支的邮件正文。")
A("")
A("## 7. 事实与未确认项")
A("")
A("- **已确认**：以上全部键数、差异、占位符、规则、动态取值与后端分支均来自工作树 `da7f699` 的直接源码/JSON 解析。")
A("- **未确认 / 需实施期验证**：")
A("  - `settings.replay_gain_${rgMode}_summary|_advice`、`versions.policy_${p}`、`${kind}.*` 等模板的全部运行时取值是否超出 en.json 中对应键集合（本清单以源码常量 + 已存在键为准）。")
A("  - 21 条英文分歧的中文定稿由后续术语票决定；本文件仅记录桌面 zh.json 现有译文与两侧英文。")
A("  - `zh` 下 `Intl.PluralRules('zh').select(n)` 与 `toLocaleString('zh')` 的界面效果未做浏览器抽查。")
A("")
A("## 8. 机器可读附件")
A("")
A("- `findings.json`：同一数据的结构化版本（21 条分歧、分组计数、375 + 724 完整键值、动态键集合、后端分支）。")
A("- `analyze.py` / `generate.py`：只读解析与生成脚本。")
A("")

with open(os.path.join(OUT, "findings.md"), "w", encoding="utf-8") as f:
    f.write("\n".join(lines))

data = {
    "shared_count": len(shared),
    "divergent_21": [{"key": k, "desktop_en": de, "server_en": se, "desktop_zh": dz} for k, de, se, dz in divergent],
    "shared_placeholder_mismatch_en": [{"key": k, "desktop_en": de, "server_en": se, "desktop_zh": dz} for k, de, se, dz in ph_shared_en],
    "shared_plural_form_keys": forms_shared,
    "desktop_only_count": len(desktop_only),
    "desktop_only_groups": dict(sorted(g.items(), key=lambda x: (-x[1], x[0]))),
    "server_only_json_count": len(server_only),
    "server_only_json_groups": dict(sorted(gso.items(), key=lambda x: (-x[1], x[0]))),
    "server_only_json": {k: sen[k] for k in server_only},
    "ts_counts": {fn: {"fr": len(ts[fn]["fr"]), "en": len(ts[fn]["en"]), "ru": len(ts[fn]["ru"])} for fn, _ in tsfiles},
    "ts_catalogs": {ns: {k: {"fr": ts[fn]["fr"][k], "en": ts[fn]["en"][k]} for k in sorted(ts[fn]["fr"])} for fn, ns in tsfiles},
}
with open(os.path.join(OUT, "findings.json"), "w", encoding="utf-8") as f:
    json.dump(data, f, ensure_ascii=False, indent=2)
print("wrote findings.md lines:", len(lines))
print("wrote findings.json bytes:", os.path.getsize(os.path.join(OUT, "findings.json")))
