# 桌面与服务端字典差异及中文可复用范围清点 — Findings

Role: `wayfinder:research` · Ticket: `.scratch/zh-i18n/issues/01-zh-catalog-diff.md` · Branch: `research/zh-catalog-diff`

## 0. 数据来源与方法（primary sources）

- 桌面：`rustmusic-desktop/ui/translations/en.json`、`zh.json`（3501 个叶子字符串键，键集完全一致）。
- 服务端 JSON：`frontend/src/lib/i18n/locales/en.json`、`fr.json`（2769 个叶子字符串键，6 种语言键集一致）。
- 服务端 TS：`frontend/src/lib/i18n/serverStrings.ts`、`ui.ts`、`messages.ts`、`errors.ts`（各 6 个语言块，fr/en/es/de/it 键数一致，ru 多 4 条复数形式）。
- 规则/约束：`frontend/src/lib/i18n/catalogs.test.ts`、`i18n.ts`、`plural.ts`、`plural.test.ts`、`errors.test.ts`。
- 键路径为点分扁平路径（与 `catalogs.test.ts:flatten` 一致）；占位符为 `/\{(\w+)\}/g` 去除 `n` 后排序比较（`catalogs.test.ts:24`）。
- 总计：共有键 2394；桌面独有 1107；服务端独有 JSON 375；TS 字典 724（265 + 167 + 175 + 117）。

## 1. 共有键中英文原文不一致的 21 条

| # | 键路径 | 桌面 en.json | 服务端 en.json | 桌面 zh.json |
| --- | --- | --- | --- | --- |
| 1 | `artist_view.decades` | `Artist's decades` | `Decades` | `艺人的年代` |
| 2 | `genres_view.picked_n` | `{n} picked` | `{n} selected` | `已选 {n} 个` |
| 3 | `genres_view.picked_one` | `{n} picked` | `1 selected` | `已选 {n} 个` |
| 4 | `lyrics.download` | `Download as text (.txt)` | `Download lyrics` | `下载为文本 (.txt)` |
| 5 | `lyrics.print` | `Print lyrics` | `Print` | `打印歌词` |
| 6 | `lyrics.print_align_left` | `Align left` | `Left` | `左对齐` |
| 7 | `lyrics.print_show_title` | `Title` | `Title and artist` | `标题` |
| 8 | `lyrics.save` | `Save next to the track` | `Save lyrics` | `保存到曲目旁` |
| 9 | `playlists_view.import_m3u_hint` | `.m3u / .m3u8 lists from foobar2000, VLC, Winamp…` | `.m3u, .m3u8 or .xspf lists from VLC, foobar2000, Winamp…` | `来自 foobar2000、VLC、Winamp 等的 .m3u / .m3u8 列表…` |
| 10 | `profil.admin_badge` | `Admin` | `admin` | `管理员` |
| 11 | `profil.avatar_choose` | `Import an image` | `Upload an image` | `导入图片` |
| 12 | `profil.create_desc` | `Name, avatar and color of the new profile.` | `Create a profile to personalize your experience` | `新个人资料的名称、头像和颜色。` |
| 13 | `profil.manage_desc` | `Choose a profile to edit it.` | `Pick a profile to edit it.` | `选择一个个人资料进行修改。` |
| 14 | `profil.select_desc` | `Select your profile to find your libraries and playlists.` | `Select your profile to find your libraries and playlists` | `选择你的个人资料，找到你的音乐库和播放列表。` |
| 15 | `servers.password_note_emby` | `Your password is not stored: RustMusic only keeps the session token issued by Emby.` | `Your password isn't stored: RustMusic only keeps the session token Emby hands out.` | `不会保存你的密码：RustMusic 只保留 Emby 颁发的会话令牌。` |
| 16 | `settings.buttons_group` | `Buttons shown` | `Shown buttons` | `显示的按钮` |
| 17 | `settings.buttons_group_hint` | `Remove the ones you don't use` | `Hide the buttons you don't use` | `隐藏不常用的按钮` |
| 18 | `settings.open_buttons` | `File and Folder` | `“File” and “Folder” buttons` | `文件和文件夹` |
| 19 | `settings.player_group_hint` | `The playback bar at the bottom of the window` | `The Now Playing pane next to the queue and lyrics` | `窗口底部的播放栏` |
| 20 | `settings.render_mode_gpu_crashed` | `GPU rendering crashed during a previous session: automatic mode now draws on the processor. Choose GPU to try again.` | `GPU rendering crashed during a previous start: automatic mode now draws on the processor. Choose GPU to try again.` | `GPU 渲染在之前的一次会话中崩溃：自动模式现改用处理器绘制。选择 GPU 可再次尝试。` |
| 21 | `settings.resume_playback_desc` | `The last track picks up at the second you left it` | `The last track or episode picks up at the second you left it, and the radio station you were listening to is back in the player` | `上一首曲目从你离开时的那一秒继续播放` |

## 2. 共有键的占位符与复数形态

- 桌面 en 与服务端 en 占位符不一致：**1 条**（仅 `genres_view.picked_one`；桌面 `{n} picked` 含 `{n}`，服务端 `1 selected` 无占位符且字面含 1；桌面中文 `已选 {n} 个` 与桌面英文一致）。
  - `genres_view.picked_one`: desktop en=`{n} picked` / server en=`1 selected` / desktop zh=`已选 {n} 个`
- 桌面 en 与桌面 zh 占位符不一致：**0 条**（共有键中文可直接复用，占位符零漂移）。
- 共有键中带复数/形态后缀的键：**60 条**（`_one` 54、`_many` 5、`_other` 1；分属 54 个词干，其中 6 个词干同时具有 `_one` 与 `_many`/`_other`：`settings.modified`、`tags.changed`、`workshop.{change,file,issue,track}`；其余 48 个仅 `_one`，其复数形式键名不遵循同词干后缀，如 `home.tracks_n`、`filters.n_tracks`）。这些键中除 `genres_view.picked_one` 外，desktop en 与 server en 原文一致，可直接复用 zh。
- 服务端 en.json 全部形态键：87（`_one` 81、`_many` 5、`_other` 1）；桌面 en.json：98（`_one` 87、`_many` 10、`_other` 1）。
- 特殊形态键：`settings.modified_one` / `settings.modified_many`（`$tc(..., "settings.modified_one", "settings.modified_many", {}, true)`，0 也用 one，桌面中文两者同值 `已更改`）；`tags.changed_one` / `tags.changed_other`（服务端用 `_other` 而非 `_n`）；`workshop.{change,file,issue,track}_one` / `_many`（非 `_n`）；`genres_view.picked_one` / `_n`（见上，占位符特殊）。
- 共有键完整形态清单（60 条）：
  - `actions.selected_one` | desktop en=`{n} selected` | server en=`{n} selected` | desktop zh=`已选择 {n} 项`
  - `actions.stars_one` | desktop en=`1 star` | server en=`1 star` | desktop zh=`1 星`
  - `artist_split.live_one` | desktop en=`Checking this artist…` | server en=`Checking this artist…` | desktop zh=`正在核对此艺人…`
  - `composers_view.performers_one` | desktop en=`performer` | server en=`performer` | desktop zh=`演奏者`
  - `genres_view.picked_one` | desktop en=`{n} picked` | server en=`1 selected` | desktop zh=`已选 {n} 个`
  - `home.track_one` | desktop en=`1 track` | server en=`1 track` | desktop zh=`1 首曲目`
  - `library_head.albums_one` | desktop en=`album` | server en=`album` | desktop zh=`专辑`
  - `library_head.artists_one` | desktop en=`artist` | server en=`artist` | desktop zh=`艺人`
  - `library_head.covers_missing_one` | desktop en=`1 album without a cover` | server en=`1 album without a cover` | desktop zh=`1 张专辑缺少封面`
  - `library_head.decades_one` | desktop en=`decade` | server en=`decade` | desktop zh=`年代`
  - `library_head.dirs_one` | desktop en=`1 folder` | server en=`1 folder` | desktop zh=`1 个文件夹`
  - `library_head.files_one` | desktop en=`file` | server en=`file` | desktop zh=`文件`
  - `library_head.folders_one` | desktop en=`folder` | server en=`folder` | desktop zh=`文件夹`
  - `library_head.genres_one` | desktop en=`genre` | server en=`genre` | desktop zh=`流派`
  - `library_head.levels_one` | desktop en=`level` | server en=`level` | desktop zh=`个等级`
  - `library_head.mixes_one` | desktop en=`mix` | server en=`mix` | desktop zh=`混合歌单`
  - `library_head.no_quality_one` | desktop en=`album without info` | server en=`album without info` | desktop zh=`张专辑无信息`
  - `library_head.own_mixes_one` | desktop en=`mix created` | server en=`mix created` | desktop zh=`已创建的混合歌单`
  - `library_head.tracks_one` | desktop en=`track` | server en=`track` | desktop zh=`曲目`
  - `library_head.undated_one` | desktop en=`undated album` | server en=`undated album` | desktop zh=`无年份专辑`
  - `library_head.untagged_one` | desktop en=`album without genre` | server en=`album without genre` | desktop zh=`无流派专辑`
  - `mini.next_one` | desktop en=`Up next · 1 track` | server en=`Up next · 1 track` | desktop zh=`接下来 · 1 首曲目`
  - `notify.added_to_one` | desktop en=`{n} track added to {name}` | server en=`{n} track added to {name}` | desktop zh=`已将 {n} 首曲目添加到 {name}`
  - `notify.next_one` | desktop en=`{n} track will play next` | server en=`{n} track will play next` | desktop zh=`{n} 首曲目将在接下来播放`
  - `notify.queue_loaded_one` | desktop en=`{n} track added to the queue` | server en=`{n} track added to the queue` | desktop zh=`已将 {n} 首曲目加入播放队列`
  - `notify.queued_one` | desktop en=`{n} track added to the queue` | server en=`{n} track added to the queue` | desktop zh=`已将 {n} 首曲目加入播放队列`
  - `player.repeat_one` | desktop en=`Repeat: this track` | server en=`Repeat: this track` | desktop zh=`循环：单曲`
  - `playlist_page.delete_confirm_one` | desktop en=`The playlist {name} and its track will be removed.` | server en=`The playlist {name} and its track will be removed.` | desktop zh=`播放列表 {name} 及其中的曲目将被移除。`
  - `playlists_view.count_one` | desktop en=`playlist` | server en=`playlist` | desktop zh=`个播放列表`
  - `playlists_view.pinned_one` | desktop en=`in the sidebar` | server en=`in the sidebar` | desktop zh=`在侧边栏中`
  - `podcasts.count_one` | desktop en=`subscription` | server en=`subscription` | desktop zh=`个订阅`
  - `podcasts.episodes_one` | desktop en=`episode` | server en=`episode` | desktop zh=`集`
  - `podcasts.new_one` | desktop en=`new episode` | server en=`new episode` | desktop zh=`个新单集`
  - `podcasts.new_short_one` | desktop en=`new` | server en=`new` | desktop zh=`新`
  - `podcasts.unplayed_one` | desktop en=`{n} unplayed` | server en=`{n} unplayed` | desktop zh=`{n} 集未播放`
  - `quality_view.mixed_one` | desktop en=`1 mixed album` | server en=`1 mixed album` | desktop zh=`1 张混合专辑`
  - `queue_panel.tracks_one` | desktop en=`{n} track` | server en=`{n} track` | desktop zh=`{n} 首曲目`
  - `queue_panel.upcoming_one` | desktop en=`{n} track` | server en=`{n} track` | desktop zh=`{n} 首曲目`
  - `radios.favorites_one` | desktop en=`favourite station` | server en=`favourite station` | desktop zh=`个收藏电台`
  - `settings.backup_playlists_one` | desktop en=`{n} playlist` | server en=`{n} playlist` | desktop zh=`{n} 个播放列表`
  - `settings.export_done_liked_one` | desktop en=`{n} liked track` | server en=`{n} liked track` | desktop zh=`{n} 首喜欢的曲目`
  - `settings.export_done_settings_one` | desktop en=`{n} setting` | server en=`{n} setting` | desktop zh=`{n} 项设置`
  - `settings.export_done_tracks_one` | desktop en=`{n} track` | server en=`{n} track` | desktop zh=`{n} 首曲目`
  - `settings.import_done_found_one` | desktop en=`{n} track found` | server en=`{n} track found` | desktop zh=`找到 {n} 首曲目`
  - `settings.import_done_missing_one` | desktop en=`{n} not found` | server en=`{n} not found` | desktop zh=`{n} 首未找到`
  - `settings.import_preview_missing_one` | desktop en=`{n} track not found in this library. Playlists will be created without it.` | server en=`{n} track not found in this library. Playlists will be created without it.` | desktop zh=`此音乐库中有 {n} 首曲目未找到。创建播放列表时将不包含该曲目。`
  - `settings.modified_many` | desktop en=`changed` | server en=`changed` | desktop zh=`已更改`
  - `settings.modified_one` | desktop en=`changed` | server en=`changed` | desktop zh=`已更改`
  - `smart.matching_one` | desktop en=`track matches` | server en=`track matches` | desktop zh=`首曲目符合`
  - `stats.plays_one` | desktop en=`{n} play` | server en=`{n} play` | desktop zh=`{n} 次播放`
  - `tags.changed_one` | desktop en=`field changed` | server en=`field changed` | desktop zh=`个字段已修改`
  - `tags.changed_other` | desktop en=`fields changed` | server en=`fields changed` | desktop zh=`个字段已修改`
  - `workshop.change_many` | desktop en=`changes` | server en=`changes` | desktop zh=`项修改`
  - `workshop.change_one` | desktop en=`change` | server en=`change` | desktop zh=`项修改`
  - `workshop.file_many` | desktop en=`files` | server en=`files` | desktop zh=`个文件`
  - `workshop.file_one` | desktop en=`file` | server en=`file` | desktop zh=`个文件`
  - `workshop.issue_many` | desktop en=`items to check` | server en=`items to check` | desktop zh=`项待检查`
  - `workshop.issue_one` | desktop en=`item to check` | server en=`item to check` | desktop zh=`项待检查`
  - `workshop.track_many` | desktop en=`tracks` | server en=`tracks` | desktop zh=`首曲目`
  - `workshop.track_one` | desktop en=`track` | server en=`track` | desktop zh=`首曲目`

## 3. 桌面独有 1107 键的分组分布（69 个顶层组）

这些键在 `frontend/src/lib/i18n/locales/en.json` 中不存在，属于桌面客户端专属范畴（服务器/账户/安装/邮件/系统托盘/更新器等），无需反向移植到服务端。

| 顶层组 | 键数 |
| --- | --- |
| servers | 166 |
| errors | 88 |
| source | 83 |
| settings | 70 |
| rename | 56 |
| workshop | 53 |
| genres_view | 31 |
| feedback | 30 |
| dates | 28 |
| fix | 27 |
| home | 27 |
| system | 27 |
| countries | 26 |
| library | 25 |
| lyrics | 24 |
| genre_split | 20 |
| notify | 19 |
| common | 17 |
| folders_popin | 16 |
| sources | 16 |
| albums_view | 15 |
| pipeline | 15 |
| search | 13 |
| sidebar | 13 |
| tracks_view | 13 |
| updater | 12 |
| about | 9 |
| player | 9 |
| actions | 8 |
| artist_split | 8 |
| artists_view | 8 |
| audit | 8 |
| import_page | 8 |
| queue_panel | 8 |
| tray | 8 |
| batch | 7 |
| history | 7 |
| menu | 7 |
| album_view | 6 |
| library_unavailable | 6 |
| playlist_export | 5 |
| stats | 5 |
| clean | 4 |
| library_head | 4 |
| mix_view | 4 |
| profil | 4 |
| window | 4 |
| folders_view | 3 |
| genre_view | 3 |
| mini | 3 |
| network_player | 3 |
| playlist_page | 3 |
| radios | 3 |
| forms | 2 |
| home_welcome | 2 |
| lastfm | 2 |
| podcasts | 2 |
| quality_view | 2 |
| scrobble | 2 |
| app | 1 |
| artist_view | 1 |
| composers_view | 1 |
| period_view | 1 |
| playlists_view | 1 |
| popins | 1 |
| sleep | 1 |
| smart | 1 |
| track_view | 1 |
| whats_new | 1 |
| **合计** | **1107** |

## 4. 服务端独有键完整清单与文案来源

### 4.0 权威语言说明

- **6 个 JSON 目录（locales/*.json）：`en.json` 为键集与占位符权威**（`catalogs.test.ts:33` 强制所有非 en 语言包含 en 的全部键；`:24` 按 en 占位符校验 ru；`:43-48` 校验 ru 占位符与非空）。`fr.json` 是默认界面语言；每种语言都已有全部 2769 条。新增 `zh.json` 时直接按 en.json 键集补齐（含 375 条服务端独有键 + 2394 条共有键），语种源文本以 en.json 为主、fr.json 作语义参照。
- **4 个 TS 字典：`fr` 块为键集权威**（`catalogs.test.ts:54-62` 用 `catalog.fr[name]` 作为基准键集校验其他语言；键名即法语短语 slug）。`en` 块与 `fr` 块键集完全相同（724 vs 724）、占位符集合逐个相同（0 不一致），但正文 704/724 条不同（`serverStrings` 263/265、`ui` 160/167、`messages` 164/175、`errors` 117/117 与 fr 文本不同）。中文补译以 **fr 文案为源**，en 文案作对照。
- TS 键与服务端 JSON 键命名空间不重叠（`server.*`/`ui.*`/`msg.*`/`errors.*` vs JSON 顶层组，交集 0）；与桌面 en.json 有 4 个完整键路径重合，均在 `errors.*`：
  - `errors.folder_not_found`（桌面 en `The new folder can't be found.` / zh `找不到新文件夹。`；服务端 fr `Dossier introuvable.` / en `Folder not found.`）
  - `errors.image_not_found`（桌面 en `The image can't be found.` / zh `找不到图片。`；服务端 fr `Image introuvable.` / en `Image not found.`）
  - `errors.playlist_not_found`（桌面 en `This playlist no longer exists.` / zh `此播放列表已不存在。`；服务端 fr `Playlist introuvable.` / en `Playlist not found.`）
  - `errors.radios_disabled`（桌面 en `Radios are turned off in Settings.` / zh `电台已在设置中关闭。`；服务端 fr `Les radios sont désactivées.` / en `Radios are disabled.`）
- 所有 375 条服务端独有 JSON 键均不在桌面 en.json / zh.json 中（桌面 en/zh 键集相同），须新译；其余 2394 条共有键可复用桌面 zh.json（其中 21 条英文分歧见第 1 节需定稿）。

### 4.1 服务端独有 JSON 键（375 条，按顶层组，源文本 = locales/en.json）

| 顶层组 | 键数 |
| --- | --- |
| settings | 53 |
| filters | 49 |
| album_split | 46 |
| found_playlists | 31 |
| genres_view | 27 |
| versions | 23 |
| lyrics | 22 |
| profil | 18 |
| track_fix | 10 |
| mix_view | 9 |
| quality_view | 9 |
| player | 8 |
| sidebar | 8 |
| library_importing | 7 |
| home | 6 |
| install_done | 6 |
| workshop | 6 |
| home_welcome | 5 |
| pipeline | 5 |
| search | 5 |
| artist_view | 4 |
| mini | 3 |
| queue_panel | 3 |
| tracks_view | 3 |
| albums_view | 2 |
| genre_view | 2 |
| notify | 2 |
| period_view | 2 |
| years_view | 1 |
| **合计** | **375** |

#### `album_split` (46)

| 键 | en.json 原文 |
| --- | --- |
| `album_split.by_artist` | `Split by artist` |
| `album_split.by_artist_text` | `Check before you confirm.` |
| `album_split.by_artist_title` | `Split by artist.` |
| `album_split.confirm` | `Split into {n} albums` |
| `album_split.confirm_none` | `Split` |
| `album_split.done` | `“{title}” split into {n} albums` |
| `album_split.done_text` | `Scanning the library again will not merge them.` |
| `album_split.edited_text` | `You can still move tracks.` |
| `album_split.edited_title` | `Suggestion edited.` |
| `album_split.hint_n` | `This album looks like {n}` |
| `album_split.hint_off` | `Ignore for this album` |
| `album_split.hint_open` | `See the suggestion` |
| `album_split.hint_text` | `{list} share the same title, in the same folder.` |
| `album_split.hint_two` | `This album looks like two` |
| `album_split.manual_text` | `then send them to a new album.` |
| `album_split.manual_title` | `Tick the tracks of one album,` |
| `album_split.menu_reunite` | `Merge the albums back` |
| `album_split.menu_split` | `Split this album…` |
| `album_split.move_to` | `Move to` |
| `album_split.new_album` | `New album` |
| `album_split.no_year` | `no year` |
| `album_split.pick_all` | `Select all` |
| `album_split.pick_none` | `None` |
| `album_split.reset` | `Back to the suggestion` |
| `album_split.reunited` | `“{title}” is a single album again` |
| `album_split.safe` | `Your files do not change. Ratings and likes are kept.` |
| `album_split.selected_n` | `{n} tracks selected` |
| `album_split.selected_one` | `1 track selected` |
| `album_split.several` | `Several artists` |
| `album_split.subtitle_n` | `Choose which album each of the {n} tracks goes to.` |
| `album_split.subtitle_one` | `This album has only one track.` |
| `album_split.sure_doubled` | `The artists and the years are different, and some track numbers appear twice.` |
| `album_split.sure_text` | `The artists and the years are different.` |
| `album_split.sure_title` | `{n} albums found.` |
| `album_split.tab_auto` | `Suggestion` |
| `album_split.tab_manual` | `By hand` |
| `album_split.title` | `Split “{title}”` |
| `album_split.tracks_n` | `{n} tracks` |
| `album_split.tracks_one` | `1 track` |
| `album_split.undo` | `Undo` |
| `album_split.undone` | `Split undone` |
| `album_split.unsure_no_year` | `The year is missing from some tags: this may be a compilation.` |
| `album_split.unsure_one_artist` | `All the tracks have the same artist. Switch to “By hand” to choose.` |
| `album_split.unsure_same_year` | `Tracks by different artists share the same year: this may be a compilation.` |
| `album_split.unsure_title` | `No safe way to split.` |
| `album_split.unsure_unclear` | `The tags are not enough to decide: this may be a compilation.` |

#### `albums_view` (2)

| 键 | en.json 原文 |
| --- | --- |
| `albums_view.hires` | `Hi-Res` |
| `albums_view.quality_clear` | `Remove the quality filter` |

#### `artist_view` (4)

| 键 | en.json 原文 |
| --- | --- |
| `artist_view.periods` | `Decades and years` |
| `artist_view.release_years` | `Release years` |
| `artist_view.whole_artist` | `Show the whole artist` |
| `artist_view.year_link` | `See this year` |

#### `filters` (49)

| 键 | en.json 原文 |
| --- | --- |
| `filters.clear_all` | `Clear all` |
| `filters.decades` | `Decades` |
| `filters.end_albums` | `{n} and up` |
| `filters.favorites` | `Favorites only` |
| `filters.formats` | `Formats` |
| `filters.genres` | `Genres` |
| `filters.genres_pick` | `Pick from {n} genres` |
| `filters.genres_search` | `Search a genre…` |
| `filters.genres_search_n` | `Search {n} genres` |
| `filters.hidden_list` | `Hidden: {list}` |
| `filters.hidden_n_more` | `Hidden: {list} and {n} more` |
| `filters.hide_small_artists` | `Hide small artists` |
| `filters.keep_albums` | `Keeps {n} albums or more` |
| `filters.kept_artist_one` | `artist kept` |
| `filters.kept_artists` | `artists kept` |
| `filters.min_albums_aria` | `Minimum number of albums per artist` |
| `filters.n_albums` | `{n} albums` |
| `filters.n_albums_one` | `1 album` |
| `filters.n_artists` | `{n} artists` |
| `filters.n_artists_one` | `1 artist` |
| `filters.n_chosen` | `{n} selected` |
| `filters.n_tracks` | `{n} tracks` |
| `filters.n_tracks_one` | `1 track` |
| `filters.no_cover` | `No cover` |
| `filters.no_genre_match` | `No genre found` |
| `filters.no_portrait` | `No portrait` |
| `filters.no_year_match` | `No year found` |
| `filters.none_hidden_artists` | `All artists are shown, even those with a single album.` |
| `filters.of_albums` | `{n} albums of {total}` |
| `filters.of_albums_one` | `1 album of {total}` |
| `filters.of_artists` | `{n} artists of {total}` |
| `filters.of_artists_one` | `1 artist of {total}` |
| `filters.of_tracks` | `{n} tracks of {total}` |
| `filters.of_tracks_one` | `1 track of {total}` |
| `filters.pill_min_albums` | `Artists with {n} albums or more` |
| `filters.quality` | `Quality` |
| `filters.see_album_one` | `Show 1 album` |
| `filters.see_albums` | `Show {n} albums` |
| `filters.see_artist_one` | `Show 1 artist` |
| `filters.see_artists` | `Show {n} artists` |
| `filters.see_track_one` | `Show 1 track` |
| `filters.see_tracks` | `Show {n} tracks` |
| `filters.show_all` | `Show all ({n})` |
| `filters.show_less` | `Less` |
| `filters.title` | `Filters` |
| `filters.type` | `Type` |
| `filters.years` | `Years` |
| `filters.years_pick` | `Pick from {n} years` |
| `filters.years_search_n` | `Search {n} years` |

#### `found_playlists` (31)

| 键 | en.json 原文 |
| --- | --- |
| `found_playlists.all_found` | `All found` |
| `found_playlists.choose` | `Choose` |
| `found_playlists.group` | `Playlists to import` |
| `found_playlists.import_n` | `Import {n} playlists` |
| `found_playlists.import_none` | `Import` |
| `found_playlists.import_one` | `Import 1 playlist` |
| `found_playlists.imported_found_n` | `{n} tracks found in the library.` |
| `found_playlists.imported_found_one` | `1 track found in the library.` |
| `found_playlists.imported_missing_n` | `{n} tracks not found.` |
| `found_playlists.imported_missing_one` | `1 track not found.` |
| `found_playlists.imported_n` | `{n} playlists imported` |
| `found_playlists.imported_one` | `Playlist “{name}” imported` |
| `found_playlists.later` | `Later` |
| `found_playlists.menu` | `Playlists found` |
| `found_playlists.menu_sub` | `In the scanned folders` |
| `found_playlists.none` | `None found` |
| `found_playlists.not_imported_n` | `{n} playlists not imported` |
| `found_playlists.not_imported_one` | `{n} playlist not imported` |
| `found_playlists.note` | `The others will not be offered again, but stay available in the Manage menu.` |
| `found_playlists.open_list` | `Open the playlist` |
| `found_playlists.open_lists` | `See the playlists` |
| `found_playlists.reading` | `Reading the playlists…` |
| `found_playlists.skipped` | `{files}: unreadable file or no track found in the library.` |
| `found_playlists.some_n` | `{n} found` |
| `found_playlists.some_one` | `1 found` |
| `found_playlists.subtitle` | `While scanning the folder “{folder}”` |
| `found_playlists.subtitle_n` | `While scanning your folders` |
| `found_playlists.title_n` | `{n} playlists found` |
| `found_playlists.title_one` | `1 playlist found` |
| `found_playlists.toast_text` | `In the folder “{folder}”, during the scan.` |
| `found_playlists.toast_text_n` | `While scanning your folders.` |

#### `genre_view` (2)

| 键 | en.json 原文 |
| --- | --- |
| `genre_view.filtered_by` | `Filtered:` |
| `genre_view.whole_genre` | `Show the whole genre` |

#### `genres_view` (27)

| 键 | en.json 原文 |
| --- | --- |
| `genres_view.before` | `Before {d}` |
| `genres_view.clear_all` | `Clear all` |
| `genres_view.hidden` | `hidden` |
| `genres_view.hidden_list` | `Hidden: {list}` |
| `genres_view.hidden_more` | `Hidden: {list} and {n} more` |
| `genres_view.kept` | `genres kept` |
| `genres_view.kept_one` | `genre kept` |
| `genres_view.key_choose` | `choose` |
| `genres_view.key_esc` | `Esc` |
| `genres_view.key_toggle` | `check` |
| `genres_view.main` | `Main` |
| `genres_view.min_aria` | `Minimum number of tracks per genre` |
| `genres_view.min_end` | `{n} and up` |
| `genres_view.min_keep` | `Keeps {n} tracks or more` |
| `genres_view.min_none` | `None` |
| `genres_view.n_genres` | `{n} genres` |
| `genres_view.n_genres_one` | `1 genre` |
| `genres_view.none_hidden` | `All genres are shown, even those with a single track.` |
| `genres_view.of_total` | `genres out of {total}` |
| `genres_view.of_total_one` | `genre out of {total}` |
| `genres_view.pill_min` | `Genres with {n} tracks or more` |
| `genres_view.search_match` | `{n} genres contain “{q}”` |
| `genres_view.search_match_one` | `1 genre contains “{q}”` |
| `genres_view.see_n` | `See {n} genres` |
| `genres_view.see_one` | `See 1 genre` |
| `genres_view.see_untagged` | `See albums without a genre` |
| `genres_view.untagged_only_desc` | `{n} albums whose tracks have no genre` |

#### `home` (6)

| 键 | en.json 原文 |
| --- | --- |
| `home.ready_desc` | `Start with a random track, or pick from the mixes below. Your listening will pick up here afterwards.` |
| `home.ready_kicker` | `Your library is ready` |
| `home.ready_title` | `{n} tracks are waiting for you.` |
| `home.shuffle_all` | `Play at random` |
| `home.subtitles_hide` | `Hide section subtitles` |
| `home.subtitles_show` | `Show section subtitles` |

#### `home_welcome` (5)

| 键 | en.json 原文 |
| --- | --- |
| `home_welcome.scan_count` | `{current} / {total} files` |
| `home_welcome.scan_desc` | `Scanning “{name}”: albums, artists and covers show up as it goes. You can already play what is ready.` |
| `home_welcome.scan_kicker` | `First scan` |
| `home_welcome.scan_listing` | `Looking for files…` |
| `home_welcome.scan_title` | `RustMusic is sorting your music.` |

#### `install_done` (6)

| 键 | en.json 原文 |
| --- | --- |
| `install_done.desc` | `Your admin account is created and you are signed in on this device.` |
| `install_done.devices` | `RustMusic Desktop and the mobile apps connect with a code: Settings › Mobile apps.` |
| `install_done.no_library` | `Add your music from the home page whenever you like.` |
| `install_done.open` | `Open RustMusic` |
| `install_done.scan` | `Scanning “{name}” starts now: albums, artists and covers show up as it goes, with progress at the bottom of the screen.` |
| `install_done.title` | `Congratulations, your server is ready!` |

#### `library_importing` (7)

| 键 | en.json 原文 |
| --- | --- |
| `library_importing.cancel` | `Cancel import` |
| `library_importing.count` | `{current} of {total} files` |
| `library_importing.desc` | `Tracks will show up here once the import is done. Feel free to browse around, it keeps going in the background.` |
| `library_importing.found` | `{n} files found` |
| `library_importing.kicker` | `Importing` |
| `library_importing.listing` | `Looking for files…` |
| `library_importing.title` | `Sorting out “{name}”` |

#### `lyrics` (22)

| 键 | en.json 原文 |
| --- | --- |
| `lyrics.autosave` | `Save lyrics automatically` |
| `lyrics.autosave_desc` | `Lyrics found on LRCLIB are written next to the audio file when it has none, and so are word-by-word timings found for lyrics that lack them (if the format keeps words). An existing file is never replaced.` |
| `lyrics.download_hint` | `Download the lyrics as text (.txt)` |
| `lyrics.format_both` | `.lrc and .lyricsfile.yaml` |
| `lyrics.format_lrc` | `.lrc (line by line)` |
| `lyrics.format_lyricsfile` | `.lyricsfile.yaml (word by word, else .lrc)` |
| `lyrics.print_font_size` | `Text size` |
| `lyrics.print_hint` | `Print the lyrics` |
| `lyrics.print_preview` | `Preview` |
| `lyrics.save_format` | `Save format` |
| `lyrics.save_format_desc` | `Any player reads .lrc; the Lyricsfile keeps word-by-word sync.` |
| `lyrics.save_hint` | `Save the lyrics next to the audio file` |
| `lyrics.saved_already` | `Already saved` |
| `lyrics.saved_already_desc` | `A lyrics file already sits next to this track: it was not replaced.` |
| `lyrics.settings_group` | `Lyrics` |
| `lyrics.settings_group_hint` | `Lyrics found online on LRCLIB` |
| `lyrics.show_lines` | `Show line by line` |
| `lyrics.show_words` | `Show word by word` |
| `lyrics.synced_only` | `Synced lyrics only` |
| `lyrics.synced_only_desc` | `Text without timestamps (neither line by line nor word by word) is neither shown nor offered for saving.` |
| `lyrics.word_sync` | `Word-by-word lyrics` |
| `lyrics.word_sync_desc` | `When the lyrics allow it, the word being sung lights up in the accent colour. If the file only has lines, word-by-word timings are looked up once on LRCLIB.` |

#### `mini` (3)

| 键 | en.json 原文 |
| --- | --- |
| `mini.past_count` | `Previous · {n} tracks` |
| `mini.past_one` | `Previous · 1 track` |
| `mini.src_sidecar` | `.lrc file` |

#### `mix_view` (9)

| 键 | en.json 原文 |
| --- | --- |
| `mix_view.composition` | `In this draw` |
| `mix_view.drawn_on` | `Drawn on {date} · renewed every day` |
| `mix_view.eras` | `Eras` |
| `mix_view.open` | `Open the mix` |
| `mix_view.page_artists_desc` | `Most present in this draw` |
| `mix_view.page_empty` | `This draw has no tracks.` |
| `mix_view.page_error` | `Unable to load this mix` |
| `mix_view.play` | `Play the mix` |
| `mix_view.undated` | `Undated` |

#### `notify` (2)

| 键 | en.json 原文 |
| --- | --- |
| `notify.already_in` | `Already in {name}` |
| `notify.already_there` | `already there: {n}` |

#### `period_view` (2)

| 键 | en.json 原文 |
| --- | --- |
| `period_view.see_albums` | `See all {n} albums` |
| `period_view.whole_period` | `Show the whole period` |

#### `pipeline` (5)

| 键 | en.json 原文 |
| --- | --- |
| `pipeline.chain_downmix` | `Multichannel downmixed to stereo` |
| `pipeline.chain_dsd_pcm` | `DSD converted to PCM {rate}` |
| `pipeline.chain_expanded` | `Sent on {n} channels` |
| `pipeline.chain_replay_gain` | `Replay Gain {db} dB` |
| `pipeline.chain_resampled` | `Resampled from {rate}` |

#### `player` (8)

| 键 | en.json 原文 |
| --- | --- |
| `player.display` | `Player display` |
| `player.display_backdrop` | `Background` |
| `player.display_hint` | `Also in Settings › Appearance › Player.` |
| `player.display_motion` | `Animation` |
| `player.genre_albums` | `{g} albums` |
| `player.panel_tabs` | `Panel content` |
| `player.stage_hide` | `Hide the player on the left` |
| `player.stage_show` | `Show the player on the left` |

#### `profil` (18)

| 键 | en.json 原文 |
| --- | --- |
| `profil.add` | `Add` |
| `profil.edit_aria` | `Edit profile {name}` |
| `profil.hint_choose` | `Choose` |
| `profil.hint_open` | `Open` |
| `profil.icon_casque` | `Headphones` |
| `profil.icon_cassette` | `Cassette` |
| `profil.icon_enceinte` | `Speaker` |
| `profil.icon_etoile` | `Star` |
| `profil.icon_lune` | `Moon` |
| `profil.icon_micro` | `Microphone` |
| `profil.icon_note` | `Note` |
| `profil.icon_onde` | `Wave` |
| `profil.icon_piano` | `Piano` |
| `profil.icon_radio` | `Radio` |
| `profil.icon_vinyle` | `Vinyl` |
| `profil.key_enter` | `Enter` |
| `profil.modify_hover` | `Edit` |
| `profil.open_aria` | `Open profile {name}` |

#### `quality_view` (9)

| 键 | en.json 原文 |
| --- | --- |
| `quality_view.composition` | `In this level` |
| `quality_view.eras` | `Eras` |
| `quality_view.formats` | `Formats` |
| `quality_view.groups` | `Groups` |
| `quality_view.in_tier` | `{name} level` |
| `quality_view.page_artists_desc` | `Most present at this level` |
| `quality_view.page_empty` | `No tracks at this level.` |
| `quality_view.page_error` | `Unable to load this level` |
| `quality_view.undated` | `Undated` |

#### `queue_panel` (3)

| 键 | en.json 原文 |
| --- | --- |
| `queue_panel.past` | `Previous` |
| `queue_panel.status_playing` | `Playing` |
| `queue_panel.title` | `Queue` |

#### `search` (5)

| 键 | en.json 原文 |
| --- | --- |
| `search.clear_recent` | `Clear all` |
| `search.hint_browse` | `browse` |
| `search.hint_open` | `open` |
| `search.hint_remove` | `remove` |
| `search.remove_recent` | `Remove {t} from recent` |

#### `settings` (53)

| 键 | en.json 原文 |
| --- | --- |
| `settings.button_footer` | `Sidebar footer` |
| `settings.button_history` | `Back / Forward` |
| `settings.button_home_subtitles` | `Section subtitles` |
| `settings.button_open` | `File · Folder` |
| `settings.button_profile` | `Profile` |
| `settings.button_profile_locked` | `Always shown: it leads to the settings, where everything can be shown again` |
| `settings.button_search` | `Search` |
| `settings.button_sidebar_moved` | `Sidebar button hidden here: it moves to the ⋯ menu of the expanded sidebar, and to the top of the collapsed one.` |
| `settings.button_sidebar_toggle` | `Collapse / expand the sidebar` |
| `settings.button_sleep` | `Sleep timer` |
| `settings.button_theme` | `Light / dark` |
| `settings.button_whats_new` | `What's new` |
| `settings.button_within_hidden` | `The sidebar footer is hidden` |
| `settings.buttons_collapsed_empty` | `Nothing to show: when collapsed, the sidebar disappears entirely.` |
| `settings.buttons_current_state` | `Current sidebar state` |
| `settings.buttons_topbar` | `Top bar` |
| `settings.open_buttons_desc` | `Play a file or folder outside a library. Also offered on the home page.` |
| `settings.output_caps_dop` | `DSD (DoP)` |
| `settings.output_caps_exclusive` | `Exclusive` |
| `settings.output_caps_float` | `float` |
| `settings.output_caps_loading` | `Querying the output…` |
| `settings.output_caps_mix` | `System mixer` |
| `settings.output_caps_none` | `Capabilities unavailable: output already held in exclusive mode, or no direct access (ALSA device other than hw:).` |
| `settings.output_caps_title` | `What this output accepts without conversion` |
| `settings.output_release` | `Release the card while paused` |
| `settings.output_release_desc` | `After this long in pause, the sound card is released: other applications get it back, even in exclusive mode, and the DAC can sleep. Resuming reopens it (up to 1.6 s on some USB DACs) and goes on from the same point. Changing this setting stops current playback.` |
| `settings.output_release_never` | `Never` |
| `settings.replay_gain_smart` | `Smart` |
| `settings.replay_gain_smart_advice` | `Ideal if you switch between albums and shuffle.` |
| `settings.replay_gain_smart_summary` | `Album gain when you listen to a whole album, track gain otherwise.` |
| `settings.search_group` | `Search` |
| `settings.search_group_hint` | `Recent searches, offered when the field is empty` |
| `settings.search_history` | `Recent searches` |
| `settings.search_history_desc` | `The last tracks, albums and artists opened from search. "Off" clears the history.` |
| `settings.search_history_off` | `Off` |
| `settings.search_history_view` | `Layout` |
| `settings.search_history_view_desc` | `A list with artist, album and year, or a row of tiles.` |
| `settings.search_view_list` | `List` |
| `settings.search_view_tiles` | `Tiles` |
| `settings.show_sleep_timer` | `Sleep timer button` |
| `settings.show_sleep_timer_desc` | `Shown in the top bar` |
| `settings.show_theme_toggle` | `Light / dark theme button` |
| `settings.show_theme_toggle_desc` | `In the top bar. The theme can also be set in Appearance.` |
| `settings.show_whats_new_button` | `What's new button` |
| `settings.show_whats_new_button_desc` | `The megaphone in the top bar, which opens what's new in this version` |
| `settings.tabs_hidden` | `{name} tab hidden` |
| `settings.tabs_hide` | `Hide this tab` |
| `settings.tabs_left` | `Move left` |
| `settings.tabs_order` | `Order and sections shown` |
| `settings.tabs_order_note` | `Drag a section to move it, “−” to hide it. Home always comes first.` |
| `settings.tabs_organize` | `Organize tabs…` |
| `settings.tabs_right` | `Move right` |
| `settings.tabs_sort` | `Default order` |

#### `sidebar` (8)

| 键 | en.json 原文 |
| --- | --- |
| `sidebar.edit_tile_hide` | `Hide {name}` |
| `sidebar.edit_tile_move` | `{name}: arrow keys to move, Delete to hide` |
| `sidebar.edit_tile_show` | `Show {name}` |
| `sidebar.edit_tiles_done` | `Done` |
| `sidebar.edit_tiles_hidden` | `Hidden` |
| `sidebar.edit_tiles_hint` | `Drag a tile to move it, “−” to hide it.` |
| `sidebar.edit_tiles_home` | `Home stays first.` |
| `sidebar.show` | `Show sidebar` |

#### `track_fix` (10)

| 键 | en.json 原文 |
| --- | --- |
| `track_fix.open` | `Missing tags: complete this track` |
| `track_fix.open_workshop` | `Open the folder in the workshop` |
| `track_fix.save_n` | `Save {n} files` |
| `track_fix.saved` | `Tags saved · {n} file(s)` |
| `track_fix.siblings_desc` | `They get the artist, album, year and genre above when they have none; title and number come from each file name.` |
| `track_fix.siblings_title` | `Also fix the {n} other incomplete tracks in this folder` |
| `track_fix.suggested` | `Suggested from the file or folder name` |
| `track_fix.suggested_from_path` | `{n} fields suggested from the file and folder names` |
| `track_fix.this_track` | `This track` |
| `track_fix.title` | `Complete this track` |

#### `tracks_view` (3)

| 键 | en.json 原文 |
| --- | --- |
| `tracks_view.all_genres` | `All genres` |
| `tracks_view.dsd` | `DSD` |
| `tracks_view.genre` | `Genre` |

#### `versions` (23)

| 键 | en.json 原文 |
| --- | --- |
| `versions.album_in` | `Play the album in` |
| `versions.change_album` | `Change the album's quality` |
| `versions.change_song` | `Change this track's quality` |
| `versions.depth` | `{b}-bit / {k} kHz` |
| `versions.edit` | `Change` |
| `versions.group` | `Albums in several qualities` |
| `versions.group_hint` | `The same album in Hi-Res and in CD quality, for example.` |
| `versions.merge` | `Combine the qualities of an album` |
| `versions.merge_desc` | `Each track is listed once. When off, the album lists all its files.` |
| `versions.only` | `This track only exists in this quality` |
| `versions.only_note_n` | `{n} tracks only exist in {name}: they stay in the list and play in that quality.` |
| `versions.only_note_one` | `1 track only exists in {name}: it stays in the list and plays in that quality.` |
| `versions.playing_in` | `Quality of the current track` |
| `versions.policy_best` | `The best one` |
| `versions.policy_best_desc` | `DSD, then Hi-Res, then CD quality. This is the default.` |
| `versions.policy_cd` | `CD quality at most` |
| `versions.policy_cd_desc` | `Avoids DSD and 24-bit, for example to a network device.` |
| `versions.policy_light` | `The lightest` |
| `versions.policy_light_desc` | `The smallest file.` |
| `versions.prefer` | `Preferred quality` |
| `versions.prefer_desc` | `The one that plays when an album exists in several qualities. A choice made on an album is kept for that album.` |
| `versions.preferred` | `Preferred: {name}` |
| `versions.song_in` | `Play this track in` |

#### `workshop` (6)

| 键 | en.json 原文 |
| --- | --- |
| `workshop.desc_from_path` | `Empty cells get what the file name and its folders say (title, number, album, year, artist).` |
| `workshop.fix_from_path` | `Fill` |
| `workshop.from_path` | `Complete from file names` |
| `workshop.issue_guessable` | `Empty fields that file names can fill` |
| `workshop.nothing_to_guess` | `Nothing to infer from the file names` |
| `workshop.suggestion_hint` | `Suggested from the file or folder name · press Enter to accept` |

#### `years_view` (1)

| 键 | en.json 原文 |
| --- | --- |
| `years_view.see_year` | `All albums from {y}` |

### 4.2 TS 字典键（724 条，源文本 = 各文件 `fr` 块）

#### `serverStrings.ts` → `server.*` (265 条键；en 块同键集；ru 块 269 条)

| 键（完整路径） | fr 原文（权威） | en 对照 |
| --- | --- | --- |
| `server.auth_email_required` | `Saisissez l'adresse email de votre compte.` | `Enter the email address of your account.` |
| `server.auth_login_required` | `Saisissez votre nom d'utilisateur ou votre email.` | `Enter your username or email.` |
| `server.auth_password_required` | `Saisissez votre mot de passe.` | `Enter your password.` |
| `server.auth_password_too_short` | `Le mot de passe doit contenir au moins 8 caractères.` | `The password must be at least 8 characters long.` |
| `server.backups` | `Sauvegardes` | `Backups` |
| `server.badge_transcoded` | `Transcodé` | `Transcoded` |
| `server.browser_mixer` | `décodé par le navigateur, mixé par le système` | `decoded by the browser, mixed by the system` |
| `server.browser_output` | `Ce navigateur` | `This browser` |
| `server.browser_output_desc` | `Lecture dans cet onglet` | `Playing in this tab` |
| `server.cue_desc` | `Ce morceau est un passage d'un fichier plus long (feuille CUE). Le serveur n'envoie que ce passage, en FLAC, sans nouvelle perte.` | `This track is a passage of a longer file (CUE sheet). The server sends only that passage, as FLAC, with no further loss.` |
| `server.decoded_by_server` | `Converti par le serveur` | `Converted by the server` |
| `server.devices` | `Appareils` | `Devices` |
| `server.eq_allpass` | `Passe-tout` | `All-pass` |
| `server.eq_bandpass` | `Passe-bande` | `Band-pass` |
| `server.eq_bass_boost` | `Basses +` | `Bass +` |
| `server.eq_bass_cut` | `Basses −` | `Bass −` |
| `server.eq_highpass` | `Passe-haut` | `High-pass` |
| `server.eq_lowpass` | `Passe-bas` | `Low-pass` |
| `server.eq_notch` | `Coupe-bande` | `Notch` |
| `server.eq_treble_boost` | `Aigus +` | `Treble +` |
| `server.eq_treble_cut` | `Aigus −` | `Treble −` |
| `server.error_devices_unavailable` | `Appareils indisponibles` | `Devices unavailable` |
| `server.error_home` | `Retour à l'accueil` | `Back to home` |
| `server.error_library_not_found` | `Bibliothèque introuvable` | `Library not found` |
| `server.error_not_found` | `Page introuvable` | `Page not found` |
| `server.error_not_found_desc` | `Cette adresse ne mène nulle part : le lien est peut-être ancien, ou l'élément a été supprimé.` | `This address leads nowhere: the link may be outdated, or the item was deleted.` |
| `server.error_playlist_not_found` | `Playlist introuvable` | `Playlist not found` |
| `server.error_retry` | `Réessayer` | `Try again` |
| `server.error_server_unavailable` | `Serveur indisponible` | `Server unavailable` |
| `server.error_settings_unavailable` | `Réglages indisponibles` | `Settings unavailable` |
| `server.error_title` | `Une erreur est survenue` | `Something went wrong` |
| `server.error_unavailable_desc` | `Le serveur n'a pas pu répondre. Vérifiez qu'il est démarré, puis réessayez.` | `The server could not answer. Check that it is running, then try again.` |
| `server.error_users_unavailable` | `Utilisateurs indisponibles` | `Users unavailable` |
| `server.forgot_sent` | `Si un compte existe pour {email}, un lien pour choisir un nouveau mot de passe vient de lui être envoyé. Il fonctionne une fois, pendant une heure.` | `If an account exists for {email}, a link to choose a new password has just been sent to it. It works once, for one hour.` |
| `server.install_browse_error` | `Impossible de lister ce dossier.` | `This folder cannot be listed.` |
| `server.install_browse_hint` | `Ouvrez un disque, puis ajoutez le dossier qui contient votre musique.` | `Open a drive, then add the folder that holds your music.` |
| `server.install_browse_offline` | `Le serveur ne répond pas.` | `The server is not responding.` |
| `server.install_dsd` | `DSD natif` | `Native DSD` |
| `server.install_duration` | `{steps} étapes · 2 min` | `{steps} steps · 2 min` |
| `server.install_final_failed` | `La validation finale a échoué — revenez vérifier les étapes précédentes.` | `Final validation failed — go back and check the previous steps.` |
| `server.install_folder` | `{count} dossier` | `{count} folder` |
| `server.install_folders` | `{count} dossiers` | `{count} folders` |
| `server.install_kicker` | `Assistant d'installation` | `Setup wizard` |
| `server.install_lyric_after` | `note après note` | `note by note` |
| `server.install_lyric_before` | `Le silence retombe` | `The silence falls` |
| `server.install_lyric_rest` | `s'élève` | `rises` |
| `server.install_lyric_sung` | `La musique` | `The music` |
| `server.install_paste` | `Coller` | `Paste` |
| `server.install_place` | `{count} emplacement` | `{count} location` |
| `server.install_places` | `{count} emplacements` | `{count} locations` |
| `server.install_sacd` | `SACD multicanal` | `Multichannel SACD` |
| `server.install_step_done` | `Étape terminée` | `Step completed` |
| `server.install_step_of` | `Étape {step} sur {total}` | `Step {step} of {total}` |
| `server.install_steps` | `Étapes de configuration` | `Setup steps` |
| `server.install_token_invalid` | `Code d'installation invalide.` | `Invalid installation code.` |
| `server.install_token_invalid_or_done` | `Code d'installation invalide ou installation déjà effectuée.` | `Invalid installation code, or installation already completed.` |
| `server.install_token_required` | `Saisissez le code affiché dans la console du serveur.` | `Enter the code shown in the server console.` |
| `server.language` | `Langue` | `Language` |
| `server.last_scan_desc` | `Dernier scan : {date}. Seuls les fichiers nouveaux ou modifiés sont relus.` | `Last scan: {date}. Only new or modified files are read again.` |
| `server.lib_artists_repaired` | `Liens d'artistes réparés.` | `Artist links repaired.` |
| `server.lib_cache_cleaned` | `Cache d'images nettoyé.` | `Image cache cleaned.` |
| `server.lib_clean_cache` | `Nettoyer le cache d'images` | `Clean image cache` |
| `server.lib_clean_cache_desc` | `Supprime les pochettes et portraits que plus rien n'utilise` | `Removes covers and portraits nothing uses anymore` |
| `server.lib_default_set` | `Bibliothèque par défaut.` | `Default library set.` |
| `server.lib_dir_added` | `Dossier ajouté : import en cours.` | `Folder added: importing.` |
| `server.lib_empty_ask_admin` | `Cette bibliothèque est vide. Un administrateur doit y ajouter un dossier du serveur.` | `This library is empty. An administrator needs to add a server folder to it.` |
| `server.lib_name_saved` | `Nom enregistré.` | `Name saved.` |
| `server.lib_repair_artists` | `Réparer les liens d'artistes` | `Repair artist links` |
| `server.lib_repair_artists_desc` | `Rejoue le partage des artistes multiples sur les morceaux` | `Re-applies multi-artist splitting to every track` |
| `server.lib_scan_started` | `Scan lancé.` | `Scan started.` |
| `server.lib_show_more` | `Afficher {n} de plus` | `Show {n} more` |
| `server.lib_stats_desc` | `Écoutes, formats, qualité, genres et artistes` | `Plays, formats, quality, genres and artists` |
| `server.lib_tags_admin_only` | `Lecture seule : seuls les administrateurs peuvent réécrire les fichiers du serveur.` | `Read-only: only administrators can rewrite files on the server.` |
| `server.lib_task_started` | `Recherche lancée en arrière-plan.` | `Search started in the background.` |
| `server.local_file` | `Fichier de l'appareil` | `File from this device` |
| `server.logout` | `Déconnexion` | `Sign out` |
| `server.mail` | `Envoi d'emails` | `Email sending` |
| `server.mobile_apps` | `Applications mobiles` | `Mobile apps` |
| `server.my_account` | `Mon compte` | `My account` |
| `server.no_library_admin` | `Un administrateur doit vous en créer une.` | `An administrator needs to create one for you.` |
| `server.online_features` | `Fonctions en ligne` | `Online features` |
| `server.open_local_hint` | `Lire un fichier de cet appareil dans l'onglet` | `Play a file from this device in the tab` |
| `server.pairing_action` | `Connecter un appareil` | `Connect a device` |
| `server.pairing_close` | `Fermer` | `Close` |
| `server.pairing_desc` | `Un QR code à scanner avec le téléphone, ou un code à saisir dans RustMusic Desktop. Valable 5 minutes, une seule fois.` | `A QR code to scan with your phone, or a code to type into RustMusic Desktop. Valid for 5 minutes, once.` |
| `server.pairing_done` | `Appareil connecté` | `Device connected` |
| `server.pairing_done_desc` | `Il apparaît dans Réglages › Appareils, où vous pouvez le déconnecter.` | `It appears in Settings › Devices, where you can sign it out.` |
| `server.pairing_expired` | `Code expiré : générez-en un nouveau.` | `Code expired: generate a new one.` |
| `server.pairing_expires` | `Expire dans {t}` | `Expires in {t}` |
| `server.pairing_hint` | `RustMusic Desktop et mobile, sans rien taper` | `RustMusic Desktop and mobile, without typing` |
| `server.pairing_localhost` | `Cette page est ouverte avec « localhost » : un téléphone ne pourra pas joindre le serveur. Ouvrez-la avec l'adresse réseau du serveur (par exemple http://192.168.1.20:3000).` | `This page is open on “localhost”: a phone won't be able to reach the server. Open it with the server's network address (for example http://192.168.1.20:3000).` |
| `server.pairing_new` | `Nouveau code` | `New code` |
| `server.pairing_scan` | `Scannez ce QR code avec l'application RustMusic, ou saisissez ce code dans RustMusic Desktop.` | `Scan this QR code with the RustMusic app, or type this code into RustMusic Desktop.` |
| `server.pairing_title` | `Applications RustMusic` | `RustMusic apps` |
| `server.play_on_network` | `Sur l'appareil réseau` | `On the network device` |
| `server.play_on_server` | `Lire sur le serveur` | `Play on the server` |
| `server.play_server` | `Lecture sur le serveur` | `Playback on the server` |
| `server.player_collapse` | `Réduire le lecteur` | `Collapse the player` |
| `server.player_expand` | `Agrandir le lecteur` | `Expand the player` |
| `server.playlist_export_no_dir` | `Le dossier d'export n'est pas encore choisi : un administrateur le règle dans les réglages du serveur. La playlist partira dès qu'il le sera.` | `No export folder yet: an administrator sets it in the server settings. The playlist will be written as soon as it is.` |
| `server.playlist_m3u_downloaded` | `Fichier .m3u téléchargé` | `.m3u file downloaded` |
| `server.profiles` | `Profils` | `Profiles` |
| `server.radio_move_earlier` | `Avancer d’une place` | `Move earlier` |
| `server.radio_move_later` | `Reculer d’une place` | `Move later` |
| `server.radio_play_on` | `Lire sur {device}` | `Play on {device}` |
| `server.radio_rename` | `Renommer` | `Rename` |
| `server.sc_help` | `Cette aide` | `This help` |
| `server.sc_repeat` | `Répétition` | `Repeat` |
| `server.sc_theme` | `Thème suivant` | `Next theme` |
| `server.send_tracks_only` | `Seuls les morceaux de la bibliothèque y partent` | `Only library tracks can be sent` |
| `server.server` | `Serveur` | `Server` |
| `server.server_card` | `Carte son du serveur` | `Server sound card` |
| `server.server_card_desc` | `Le serveur reprend la file sur sa sortie audio` | `The server takes over the queue on its audio output` |
| `server.server_queue` | `File du serveur` | `Server queue` |
| `server.settings_2fa_off` | `Un code à 6 chiffres de votre application, en plus du mot de passe.` | `A 6-digit code from your app, on top of the password.` |
| `server.settings_2fa_on` | `Activée · {n} code(s) de secours restant(s)` | `On · {n} recovery code(s) left` |
| `server.settings_account_desc` | `Votre identité sur ce serveur et la sécurité de votre compte.` | `Your identity on this server and your account's security.` |
| `server.settings_account_hint` | `Identité, mot de passe, 2FA` | `Identity, password, 2FA` |
| `server.settings_apo_desc` | `Collez un préréglage Equalizer APO ou AutoEQ (casque, enceintes).` | `Paste an Equalizer APO or AutoEQ preset (headphones, speakers).` |
| `server.settings_apo_ignored` | `Ligne {line} ignorée ({reason}) : {text}` | `Line {line} ignored ({reason}): {text}` |
| `server.settings_apps_desc` | `Connectez RustMusic Desktop et mobile, ou une application compatible Subsonic.` | `Connect RustMusic Desktop and mobile, or a Subsonic-compatible app.` |
| `server.settings_apps_hint` | `Appairage, accès Subsonic` | `Pairing, Subsonic access` |
| `server.settings_apps_none` | `Un identifiant et un mot de passe propres à ce profil, pour DSub, Symfonium, play:Sub…` | `A login and password for this profile, for DSub, Symfonium, play:Sub…` |
| `server.settings_audio_desc` | `La carte son du serveur : sortie, mode bit-perfect, rééchantillonnage, volume et égaliseur.` | `The server's sound card: output, bit-perfect mode, resampling, volume and equaliser.` |
| `server.settings_backup_delete_confirm` | `Supprimer la sauvegarde « {name} » ? Elle ne pourra plus être restaurée.` | `Delete backup “{name}”? It can no longer be restored.` |
| `server.settings_backups_desc` | `Copies de la base du serveur, à télécharger ou restaurer.` | `Copies of the server database, to download or restore.` |
| `server.settings_backups_hint` | `Copies de la base` | `Database copies` |
| `server.settings_backups_link_desc` | `Copies complètes de la base du serveur, restaurables.` | `Full copies of the server database, restorable.` |
| `server.settings_browser` | `le navigateur` | `the browser` |
| `server.settings_buffer_ms_desc` | `Taille du tampon de la carte son ; 0 laisse le pilote choisir.` | `Sound card buffer size; 0 lets the driver choose.` |
| `server.settings_buffer_seconds_desc` | `Combien de secondes sont décodées d'avance.` | `How many seconds are decoded ahead.` |
| `server.settings_buffers` | `Mémoire tampon` | `Buffering` |
| `server.settings_clean_done` | `Cache d'images nettoyé.` | `Image cache cleaned.` |
| `server.settings_copy` | `Copier` | `Copy` |
| `server.settings_copy_path` | `Copier le chemin` | `Copy path` |
| `server.settings_data_dir_desc` | `Base, pochettes, journaux et sauvegardes du serveur ; la base pèse {size}.` | `Server database, covers, logs and backups; the database weighs {size}.` |
| `server.settings_devices_desc` | `Les appareils connectés à votre compte, et les dernières connexions.` | `Devices signed in to your account, and recent sign-ins.` |
| `server.settings_devices_hint` | `Sessions, historique` | `Sessions, history` |
| `server.settings_dlna_library` | `{n} morceaux, partagés sur le réseau une fois cochée` | `{n} tracks, shared on the network once ticked` |
| `server.settings_dlna_need_library` | `Cochez au moins une bibliothèque à partager ci-dessous.` | `Tick at least one library to share below.` |
| `server.settings_effects_auto_reduced` | `Ce navigateur demande moins d'animations : « Auto » les allège.` | `This browser asks for reduced motion: “Auto” lightens effects.` |
| `server.settings_eq_preamp` | `Pré-ampli : {db} dB` | `Preamp: {db} dB` |
| `server.settings_eq_presets` | `Préréglages` | `Presets` |
| `server.settings_export_admin_note` | `Le dossier d'export et le format sont choisis par un administrateur.` | `The export folder and format are chosen by an administrator.` |
| `server.settings_export_dir_desc` | `Un dossier sur la machine du serveur (partage réseau, NAS).` | `A folder on the server machine (network share, NAS).` |
| `server.settings_general_desc` | `Lecture, langue et intégration au navigateur.` | `Playback, language and browser integration.` |
| `server.settings_general_hint` | `Lecture, navigateur, langue` | `Playback, browser, language` |
| `server.settings_language_desc` | `Retenue par ce navigateur ; la page se recharge.` | `Remembered by this browser; the page reloads.` |
| `server.settings_logs_all` | `Tout` | `All` |
| `server.settings_logs_count` | `{n} lignes` | `{n} lines` |
| `server.settings_logs_empty` | `Journal vide.` | `Log is empty.` |
| `server.settings_logs_errors` | `Erreurs` | `Errors` |
| `server.settings_logs_warnings` | `Avertissements` | `Warnings` |
| `server.settings_mail_desc` | `Les e-mails d'invitation et de mot de passe oublié.` | `Invitation and forgotten-password e-mails.` |
| `server.settings_mail_hint` | `SMTP, adresse publique` | `SMTP, public address` |
| `server.settings_media_controls_desc` | `Touches multimédia du clavier, écran de verrouillage et notifications du système pilotent la lecture.` | `Keyboard media keys, lock screen and system notifications control playback.` |
| `server.settings_nav_account` | `Compte` | `Account` |
| `server.settings_nav_server` | `Serveur` | `Server` |
| `server.settings_network_player` | `Lecteur réseau` | `Network player` |
| `server.settings_never` | `Jamais` | `Never` |
| `server.settings_online_hint` | `Podcasts, radios, suivi d'écoute` | `Podcasts, radios, scrobbling` |
| `server.settings_online_server_hint` | `Ce que le serveur ouvre à tous les profils` | `What the server opens to every profile` |
| `server.settings_password_mismatch` | `Les deux mots de passe ne correspondent pas.` | `The two passwords don't match.` |
| `server.settings_play_on_start_desc` | `Ce que vous écoutiez (morceau, épisode ou radio) repart dès l'ouverture de la page. Le navigateur peut demander un premier clic.` | `What you were listening to (track, episode or radio) starts as soon as the page opens. The browser may require a first click.` |
| `server.settings_preload_desc` | `Le morceau est lu en mémoire avant la lecture, jusqu'à cette taille.` | `The track is read into memory before playback, up to this size.` |
| `server.settings_prevent_sleep_desc` | `L'écran reste allumé pendant la lecture, tant que l'onglet est affiché.` | `The screen stays on during playback while the tab is visible.` |
| `server.settings_profile_active` | `Actif` | `Active` |
| `server.settings_profile_edit` | `Modifier « {name} »` | `Edit “{name}”` |
| `server.settings_profiles_desc` | `Chaque profil a ses bibliothèques, ses playlists et ses réglages.` | `Each profile has its own libraries, playlists and settings.` |
| `server.settings_profiles_hint` | `Qui écoute, avatars` | `Who's listening, avatars` |
| `server.settings_radio_country` | `Pays des radios` | `Radio country` |
| `server.settings_radio_country_desc` | `Classement des stations les plus écoutées, sur la page Radios. Automatique : le pays de votre navigateur.` | `Chart of the most listened-to stations on the Radios page. Automatic: your browser's country.` |
| `server.settings_resampler_note` | `Utilisé seulement quand le DAC refuse la fréquence du fichier. Plus la qualité est haute, plus le processeur du serveur travaille.` | `Only used when the DAC refuses the file's sample rate. Higher quality means more work for the server's CPU.` |
| `server.settings_saving` | `Enregistrement…` | `Saving…` |
| `server.settings_server_desc` | `Le nom du serveur, sa version et son journal.` | `The server's name, version and log.` |
| `server.settings_server_hint` | `Nom, mises à jour, journal` | `Name, updates, log` |
| `server.settings_server_wide` | `Réglage commun à tout le serveur.` | `Applies to the whole server.` |
| `server.settings_session_meta` | `{ip} · dernière activité {date}` | `{ip} · last active {date}` |
| `server.settings_shortcut_fixed` | `Touche du lecteur, fixe` | `Player key, fixed` |
| `server.settings_stack_server` | `Serveur` | `Server` |
| `server.settings_startup_hint` | `Ce qui se passe à l'ouverture de la page` | `What happens when the page opens` |
| `server.settings_system_default` | `Périphérique par défaut du système` | `System default device` |
| `server.settings_system_hint` | `Ce que l'onglet montre au système et dans l'en-tête` | `What the tab shows to the system and in the header` |
| `server.settings_task_started` | `Lancé sur le serveur ; la barre d'état suit la progression.` | `Started on the server; the status bar shows progress.` |
| `server.settings_transcode_cache_desc` | `Fichiers convertis (DSD, SACD, AAC…) gardés pour les téléchargements des applications, et limite des conversions simultanées.` | `Converted files (DSD, SACD, AAC…) kept for app downloads, and the limit on simultaneous conversions.` |
| `server.settings_transcode_cache_hint` | `Téléchargements convertis` | `Converted downloads` |
| `server.settings_update_available` | `Version {version} disponible` | `Version {version} available` |
| `server.settings_update_error` | `Vérification impossible` | `Check failed` |
| `server.settings_update_see` | `Voir` | `View` |
| `server.settings_update_uptodate` | `À jour (version {version})` | `Up to date (version {version})` |
| `server.settings_user_edit` | `Modifier « {name} »` | `Edit “{name}”` |
| `server.settings_user_meta` | `{email} · dernière connexion {date}` | `{email} · last sign-in {date}` |
| `server.settings_users_desc` | `Les comptes qui peuvent se connecter à ce serveur.` | `The accounts that can sign in to this server.` |
| `server.settings_users_hint` | `Comptes, invitations` | `Accounts, invitations` |
| `server.settings_web_version` | `Interface web du serveur` | `Server web interface` |
| `server.shortcuts` | `Raccourcis clavier` | `Keyboard shortcuts` |
| `server.show_again_hint` | `Elle se réaffiche depuis le « … » des Playlists.` | `Show it again from the Playlists “…” menu.` |
| `server.show_more` | `Afficher {n} de plus` | `Show {n} more` |
| `server.size_b` | `o` | `B` |
| `server.size_gb` | `Go` | `GB` |
| `server.size_kb` | `Ko` | `KB` |
| `server.size_mb` | `Mo` | `MB` |
| `server.size_tb` | `To` | `TB` |
| `server.smart_preview` | `Aperçu` | `Preview` |
| `server.stats_no_library` | `Aucune bibliothèque pour l'instant : ajoutez-en une pour voir ses statistiques.` | `No library yet: add one to see its statistics.` |
| `server.stream_lossy` | `Économie de données : AAC {k} kbit/s` | `Data saver: AAC {k} kbit/s` |
| `server.stream_quality` | `Qualité de l'écoute` | `Listening quality` |
| `server.stream_quality_aac` | `AAC {k} kbit/s` | `AAC {k} kbit/s` |
| `server.stream_quality_auto` | `Automatique (AAC 160 sur réseau mobile)` | `Automatic (AAC 160 on mobile networks)` |
| `server.stream_quality_desc` | `Dans ce lecteur. AAC (avec perte) consomme bien moins de données : utile en 4G. Le changement vaut pour le morceau suivant.` | `In this player. AAC (lossy) uses far less data: useful on mobile networks. Applies from the next track.` |
| `server.stream_quality_original` | `Sans perte (fichier d'origine)` | `Lossless (original file)` |
| `server.subsonic_apps` | `Applications Subsonic` | `Subsonic apps` |
| `server.tags_apply_n` | `Appliquer ({n})` | `Apply ({n})` |
| `server.tags_match_tracks` | `{n} pistes` | `{n} tracks` |
| `server.tags_multi_hint` | `{n} fichiers : seuls les champs modifiés sont réécrits. Un champ vidé est effacé.` | `{n} files: only changed fields are rewritten. A field you empty is erased.` |
| `server.tags_rename_help` | `Champs : {fields} · {alt} le premier renseigné · {opt} omis si vide · « / » crée des dossiers.` | `Fields: {fields} · {alt} the first one filled in · {opt} left out if empty · “/” creates folders.` |
| `server.tags_rename_n` | `Renommer ({n})` | `Rename ({n})` |
| `server.tags_rename_summary` | `{ready} prêt(s) · {blocked} bloqué(s) · {unchanged} inchangé(s)` | `{ready} ready · {blocked} blocked · {unchanged} unchanged` |
| `server.task_covers` | `Pochettes` | `Covers` |
| `server.task_portraits` | `Portraits` | `Portraits` |
| `server.tc_active` | `Conversions en cours : {count}` | `Conversions in progress: {count}` |
| `server.tc_clear` | `Tout vider` | `Clear all` |
| `server.tc_clear_confirm` | `Vider le cache de conversion ? Les {count} fichiers convertis seront effacés et reconvertis au prochain téléchargement.` | `Clear the conversion cache? The {count} converted files will be deleted and converted again on the next download.` |
| `server.tc_delete_old` | `Effacer les fichiers convertis de l'ancien dossier` | `Delete the converted files in the old folder` |
| `server.tc_delete_old_hint` | `Sinon, ils restent sur le disque, hors du cache.` | `Otherwise they stay on disk, outside the cache.` |
| `server.tc_dir` | `Dossier du cache` | `Cache folder` |
| `server.tc_dir_change` | `Changer de dossier repart d'un cache vide.` | `Changing the folder starts from an empty cache.` |
| `server.tc_dir_hint` | `Chemin absolu sur le serveur, créé au besoin. Vide : {path}` | `Absolute path on the server, created if needed. Empty: {path}` |
| `server.tc_disabled` | `Cache coupé : les téléchargements convertis partent au fil de l'eau, sans taille connue ni reprise.` | `Cache off: converted downloads are streamed on the fly, with no known size and no resume.` |
| `server.tc_empty` | `Aucun fichier converti pour l'instant : ils arrivent avec les téléchargements des applications.` | `No converted files yet: they arrive with app downloads.` |
| `server.tc_files_hint` | `Le plus récemment servi d'abord` | `Most recently served first` |
| `server.tc_files_many` | `{count} fichiers` | `{count} files` |
| `server.tc_files_one` | `{count} fichier` | `{count} file` |
| `server.tc_files_title` | `Fichiers convertis` | `Converted files` |
| `server.tc_free` | `{free} libres sur le disque` | `{free} free on disk` |
| `server.tc_hits_many` | `{count} utilisations` | `{count} uses` |
| `server.tc_hits_one` | `{count} utilisation` | `{count} use` |
| `server.tc_invalid_parallel` | `De 1 à 64.` | `From 1 to 64.` |
| `server.tc_invalid_size` | `Indiquez une taille en Go (0 ou plus).` | `Enter a size in GB (0 or more).` |
| `server.tc_last_used` | `servi le {date}` | `served {date}` |
| `server.tc_max_parallel` | `Conversions simultanées` | `Simultaneous conversions` |
| `server.tc_max_parallel_hint` | `Lecture et téléchargements ensemble ; au-delà, on attend. Par défaut : {count}.` | `Playback and downloads together; beyond that, requests wait. Default: {count}.` |
| `server.tc_max_size` | `Taille maximale (Go)` | `Maximum size (GB)` |
| `server.tc_max_size_hint` | `0 coupe le cache. Au-delà, les fichiers les moins récemment servis sont effacés.` | `0 turns the cache off. Beyond it, the least recently served files are deleted.` |
| `server.tc_next` | `Suivants` | `Next` |
| `server.tc_page` | `{from}–{to} sur {total}` | `{from}–{to} of {total}` |
| `server.tc_previous` | `Précédents` | `Previous` |
| `server.tc_remove` | `Retirer du cache` | `Remove from cache` |
| `server.tc_remove_confirm` | `Retirer « {title} » du cache ? Il sera reconverti au prochain téléchargement.` | `Remove “{title}” from the cache? It will be converted again on the next download.` |
| `server.tc_settings_hint` | `Dossier, taille, conversions simultanées` | `Folder, size, simultaneous conversions` |
| `server.tc_settings_title` | `Réglages` | `Settings` |
| `server.tc_unknown_track` | `Morceau inconnu` | `Unknown track` |
| `server.tc_usage_of` | `{used} sur {max}` | `{used} of {max}` |
| `server.tc_usage_title` | `Place occupée` | `Space used` |
| `server.theme` | `Thème` | `Theme` |
| `server.transcode_cache` | `Cache de conversion` | `Conversion cache` |
| `server.transcoded_desc` | `Le serveur convertit ce format, que le navigateur ne lit pas, en FLAC sans perte avant de l'envoyer.` | `The server converts this format, which the browser can't play, to lossless FLAC before sending it.` |
| `server.transport_cue` | `Passage extrait et envoyé en FLAC par le serveur` | `Passage cut out and sent as FLAC by the server` |
| `server.transport_direct` | `Fichier envoyé tel quel` | `File sent as is` |
| `server.transport_flac` | `Transcodé en FLAC par le serveur` | `Transcoded to FLAC by the server` |
| `server.users` | `Utilisateurs` | `Users` |
| `server.whats_new_hide` | `Ne plus afficher à l'arrivée` | `Don't show on arrival` |
| `server.wn_history` | `Historique` | `History` |
| `server.wn_live_title` | `Titre en direct` | `Live title` |
| `server.wn_offline` | `Hors ligne` | `Offline` |

#### `ui.ts` → `ui.*` (167 条键；en 块同键集；ru 块 167 条)

| 键（完整路径） | fr 原文（权威） | en 对照 |
| --- | --- | --- |
| `ui.8_caracteres_minimum` | `8 caractères minimum` | `8 characters minimum` |
| `ui.activer_la_double_authentification` | `Activer la double authentification` | `Enable two-factor authentication` |
| `ui.adresse_d_expedition` | `Adresse d'expédition` | `Sender address` |
| `ui.adresse_publique_du_serveur` | `Adresse publique du serveur` | `Public server address` |
| `ui.agrandir_l_image` | `Agrandir l'image` | `Enlarge the image` |
| `ui.ajouter_ce_dossier` | `Ajouter ce dossier` | `Add this folder` |
| `ui.ajuster_a_l_ecran` | `Ajuster à l'écran` | `Fit to screen` |
| `ui.appareils_connectes` | `Appareils connectés` | `Connected devices` |
| `ui.artiste_album` | `Artiste album` | `Artist album` |
| `ui.aucun_appareil_choisi_reglages_appareils` | `Aucun appareil choisi : Réglages › Appareils du réseau.` | `No device selected: Settings › Network devices.` |
| `ui.aucun_lot_pour_l_instant` | `Aucun lot pour l'instant.` | `No batches yet.` |
| `ui.aucun_sous_dossier` | `Aucun sous-dossier.` | `No subfolders.` |
| `ui.aucune_connexion_enregistree` | `Aucune connexion enregistrée.` | `No sign-ins recorded.` |
| `ui.aucune_ecoute_pour_l_instant` | `Aucune écoute pour l'instant.` | `No plays yet.` |
| `ui.aucune_pochette_trouvee` | `Aucune pochette trouvée.` | `No cover found.` |
| `ui.aucune_sauvegarde_pour_l_instant` | `Aucune sauvegarde pour l'instant.` | `No backups yet.` |
| `ui.aucune_session_ouverte` | `Aucune session ouverte.` | `No open sessions.` |
| `ui.avance_de_decodage_s` | `Avance de décodage (s)` | `Decoding lead (s)` |
| `ui.avertissements_et_erreurs_du_serveur_les` | `Avertissements et erreurs du serveur, les plus récents d'abord.` | `Server warnings and errors, most recent first.` |
| `ui.base` | `Base` | `Database` |
| `ui.besoin_d_aide` | `Besoin d'aide ?` | `Need help?` |
| `ui.bienvenue_sur` | `Bienvenue sur` | `Welcome to` |
| `ui.carte_son` | `Carte son` | `Sound card` |
| `ui.ce_compte_aura_tous_les_droits_sur_le_se` | `Ce compte aura tous les droits sur le serveur : gestion des bibliothèques, des utilisateurs et des réglages.` | `This account will have full rights on the server: managing libraries, users and settings.` |
| `ui.cet_appareil` | `Cet appareil` | `This device` |
| `ui.changer_de_mot_de_passe_deconnecte_vos_a` | `Changer de mot de passe déconnecte vos autres appareils.` | `Changing your password signs out your other devices.` |
| `ui.changer_l_avatar` | `Changer l'avatar` | `Change avatar` |
| `ui.changer_le_mot_de_passe` | `Changer le mot de passe` | `Change password` |
| `ui.chaque_profil_a_ses_bibliotheques_ses_pl` | `Chaque profil a ses bibliothèques, ses playlists et ses favoris. Chaque appareil garde le profil choisi.` | `Each profile has its own libraries, playlists and favourites. Each device remembers the chosen profile.` |
| `ui.chercher_en_ligne` | `Chercher en ligne` | `Search online` |
| `ui.chercher_les_pochettes` | `Chercher les pochettes` | `Find covers` |
| `ui.code` | `Code` | `Code` |
| `ui.code_affiche_par_l_application` | `Code affiché par l'application` | `Code shown by the app` |
| `ui.code_d_installation` | `Code d'installation` | `Installation code` |
| `ui.codes_de_secours_notez_les_maintenant_il` | `Codes de secours : notez-les maintenant, ils ne seront plus affichés. Chacun remplace une fois le code de l'application.` | `Recovery codes: write them down now, they won't be shown again. Each replaces the app code once.` |
| `ui.commencer_l_installation` | `Commencer l'installation` | `Start the installation` |
| `ui.compte_actif` | `Compte actif` | `Active account` |
| `ui.compte_administrateur` | `Compte administrateur` | `Administrator account` |
| `ui.confirmation` | `Confirmation` | `Confirmation` |
| `ui.connectez_vous_pour_retrouver_votre_bibl` | `Connectez-vous pour retrouver votre bibliothèque.` | `Sign in to find your library.` |
| `ui.connexion` | `Connexion` | `Sign in` |
| `ui.copies_de_la_base_comptes_bibliotheques` | `Copies de la base (comptes, bibliothèques, playlists, réglages), prises à chaud. Les dix plus récentes sont gardées dans le dossier backups du serveur.` | `Copies of the database (accounts, libraries, playlists, settings), taken live. The ten most recent are kept in the server's backups folder.` |
| `ui.creer_et_importer` | `Créer et importer` | `Create and import` |
| `ui.creer_le_compte` | `Créer le compte` | `Create the account` |
| `ui.creer_un_acces` | `Créer un accès` | `Create access` |
| `ui.creez_votre_profil_d_ecoute_et_indiquez` | `Créez votre profil d'écoute et indiquez où vit votre musique. Vous pourrez ajouter d'autres bibliothèques plus tard.` | `Create your listening profile and say where your music lives. You can add other libraries later.` |
| `ui.dans_l_application_choisissez_un_serveur` | `Dans l'application, choisissez un serveur « Subsonic » (ou OpenSubsonic) avec l'adresse, l'identifiant et le mot de passe ci-dessus. Hors de chez vous, l'adresse doit être joignable depuis Internet (voir la documentation HTTPS).` | `In the app, choose a "Subsonic" (or OpenSubsonic) server with the address, login and password above. Away from home, the address must be reachable from the Internet (see the HTTPS documentation).` |
| `ui.date` | `Date` | `Date` |
| `ui.deconnecter_les_applications` | `Déconnecter les applications` | `Disconnect the apps` |
| `ui.demander_un_nouveau_lien` | `Demander un nouveau lien` | `Request a new link` |
| `ui.deplacer_pochettes_et_lrc_avec` | `Déplacer pochettes et .lrc avec` | `Move covers and .lrc along` |
| `ui.derniere_utilisation` | `Dernière utilisation` | `Last used` |
| `ui.des_modifications_ne_sont_pas_enregistre` | `Des modifications ne sont pas enregistrées : le renommage utilise les tags actuels des fichiers.` | `Some changes are not saved: renaming uses the files' current tags.` |
| `ui.desactiver` | `Désactiver` | `Disable` |
| `ui.documentation_et_communaute` | `Documentation & communauté` | `Documentation & community` |
| `ui.dossiers_musicaux` | `Dossiers musicaux` | `Music folders` |
| `ui.double_authentification` | `Double authentification` | `Two-factor authentication` |
| `ui.ecoutez_ce_profil_depuis_une_application` | `Écoutez ce profil depuis une application compatible Subsonic (Symfonium, DSub, play:Sub, Substreamer, Feishin…). Elle reçoit un mot de passe d'application, jamais celui de votre compte.` | `Listen to this profile from a Subsonic-compatible app (Symfonium, DSub, play:Sub, Substreamer, Feishin…). It gets an app password, never your account password.` |
| `ui.efface_comptes_bibliotheques_playlists_e` | `Efface comptes, bibliothèques, playlists et réglages au prochain redémarrage, puis relance l'assistant d'installation. Les fichiers de musique ne sont pas touchés ; une sauvegarde est prise avant.` | `Erases accounts, libraries, playlists and settings at the next restart, then relaunches the setup wizard. Music files are not touched; a backup is taken first.` |
| `ui.effacer_le_champ` | `Effacer le champ` | `Clear the field` |
| `ui.egaliseur` | `Égaliseur` | `Equalizer` |
| `ui.email` | `Email` | `Email` |
| `ui.en_plus_du_mot_de_passe_un_code_a_6_chif` | `En plus du mot de passe, un code à 6 chiffres de votre application d'authentification (Aegis, Google Authenticator, 1Password…).` | `In addition to the password, a 6-digit code from your authenticator app (Aegis, Google Authenticator, 1Password…).` |
| `ui.enregistrer` | `Enregistrer` | `Save` |
| `ui.envoi_d_emails` | `Envoi d'emails` | `Email sending` |
| `ui.envoyer_le_lien` | `Envoyer le lien` | `Send the link` |
| `ui.envoyer_un_email_de_test` | `Envoyer un email de test` | `Send a test email` |
| `ui.envoyer_une_image` | `Envoyer une image` | `Upload an image` |
| `ui.eviter_l_ecretage_d_apres_le_pic_du_fich` | `Éviter l'écrêtage (d'après le pic du fichier)` | `Prevent clipping (from the file's peak)` |
| `ui.ex_admin_david_melomane` | `Ex : admin, david, melomane…` | `E.g. admin, david, musiclover…` |
| `ui.ex_david_salon_invites` | `Ex : David, Salon, Invités…` | `E.g. David, Living room, Guests…` |
| `ui.ex_https_musique_exemple_com` | `Ex : https://musique.exemple.com` | `E.g. https://music.example.com` |
| `ui.ex_ma_musique_hi_res_vinyles` | `Ex : Ma musique, Hi-Res, Vinyles…` | `E.g. My music, Hi-Res, Vinyl…` |
| `ui.ex_ma_musique_vinyles_rippes_jazz` | `Ex : Ma musique, Vinyles rippés, Jazz…` | `E.g. My music, Ripped vinyl, Jazz…` |
| `ui.ex_prenom_nom_domaine_com` | `Ex : prenom.nom@domaine.com` | `E.g. firstname.lastname@domain.com` |
| `ui.ex_rustmusic_du_salon_serveur_hi_fi_nas` | `Ex : RustMusic du salon, Serveur Hi-Fi, NAS Musique…` | `E.g. Living room RustMusic, Hi-Fi server, Music NAS…` |
| `ui.ex_rustmusic_musique_exemple_com` | `Ex : RustMusic <musique@exemple.com>` | `E.g. RustMusic <music@example.com>` |
| `ui.ex_smtp_exemple_com` | `Ex : smtp.exemple.com` | `E.g. smtp.example.com` |
| `ui.export_et_import` | `Export et import` | `Export and import` |
| `ui.fermer_l_image` | `Fermer l'image` | `Close the image` |
| `ui.file_du_serveur` | `File du serveur` | `Server queue` |
| `ui.finalisation` | `Finalisation` | `Finishing` |
| `ui.haute_qualite` | `Haute qualité` | `High quality` |
| `ui.historique_des_connexions` | `Historique des connexions` | `Sign-in history` |
| `ui.importer_un_m3u` | `Importer un M3U` | `Import an M3U` |
| `ui.importer_un_prereglage_equalizer_apo_aut` | `Importer un préréglage Equalizer APO / AutoEQ` | `Import an Equalizer APO / AutoEQ preset` |
| `ui.indiquez_l_adresse_email_de_votre_compte` | `Indiquez l'adresse email de votre compte : nous vous envoyons un lien pour choisir un nouveau mot de passe.` | `Enter your account's email address: we'll send you a link to choose a new password.` |
| `ui.installation_du_serveur` | `Installation du serveur` | `Server installation` |
| `ui.journal` | `Journal` | `Log` |
| `ui.la_carte_son_de_la_machine_qui_fait_tour` | `La carte son de la machine qui fait tourner RustMusic, pour écouter sur ses enceintes ou son DAC. Pilotée depuis le bouton « Serveur » du lecteur.` | `The sound card of the machine running RustMusic, to listen on its speakers or DAC. Controlled from the player's "Server" button.` |
| `ui.la_derniere_version_publiee_de_rustmusic` | `La dernière version publiée de RustMusic Server. La mise à jour passe par votre déploiement (nouvelle image Docker, nouveau binaire du service).` | `The latest published version of RustMusic Server. Updating goes through your deployment (new Docker image, new service binary).` |
| `ui.la_lecture_se_lance_depuis_le_menu_d_un` | `La lecture se lance depuis le menu d'un morceau ou d'un album (« Sur l'appareil réseau ») et se pilote depuis le bouton « Serveur » du lecteur.` | `Start playback from a track or album menu ("On the network device") and control it from the player's "Server" button.` |
| `ui.lancer_l_installation` | `Lancer l'installation` | `Run the installation` |
| `ui.le_dac_recoit_le_fichier_sans_mixage_ni` | `Le DAC reçoit le fichier sans mixage ni rééchantillonnage ; le DSD part en DoP s'il l'accepte, sinon converti en PCM. Repli en partagé si le périphérique refuse.` | `The DAC receives the file without mixing or resampling; DSD goes out as DoP if accepted, otherwise converted to PCM. Falls back to shared mode if the device refuses.` |
| `ui.le_nom_affiche_sur_la_page_de_connexion` | `Le nom affiché sur la page de connexion et dans le titre de l'onglet.` | `The name shown on the sign-in page and in the tab title.` |
| `ui.le_serveur_smtp_qu_utilise_rustmusic_pou` | `Le serveur SMTP qu'utilise RustMusic pour envoyer ses emails, comme les liens de réinitialisation de mot de passe.` | `The SMTP server RustMusic uses to send its emails, such as password reset links.` |
| `ui.lecture_pause` | `Lecture/pause` | `Play/pause` |
| `ui.les_50_dernieres_tentatives_sur_votre_co` | `Les 50 dernières tentatives sur votre compte, réussies ou non.` | `The last 50 attempts on your account, successful or not.` |
| `ui.les_comptes_qui_peuvent_se_connecter_a_c` | `Les comptes qui peuvent se connecter à ce serveur.` | `The accounts that can sign in to this server.` |
| `ui.les_navigateurs_et_applications_connecte` | `Les navigateurs et applications connectés à votre compte. Révoquez ceux que vous ne reconnaissez pas.` | `Browsers and apps connected to your account. Revoke the ones you don't recognise.` |
| `ui.les_podcasts_sont_desactives_sur_ce_serv` | `Les podcasts sont désactivés sur ce serveur. Un administrateur peut les activer dans Réglages › Fonctions en ligne.` | `Podcasts are disabled on this server. An administrator can enable them in Settings › Online features.` |
| `ui.les_radios_sont_desactivees_sur_ce_serve` | `Les radios sont désactivées sur ce serveur. Un administrateur peut les activer dans Réglages › Fonctions en ligne.` | `Radios are disabled on this server. An administrator can enable them in Settings › Online features.` |
| `ui.lien_invalide` | `Lien invalide` | `Invalid link` |
| `ui.mises_a_jour` | `Mises à jour` | `Updates` |
| `ui.mon_compte` | `Mon compte` | `My account` |
| `ui.mot_de_passe_actuel` | `Mot de passe actuel` | `Current password` |
| `ui.mot_de_passe_oublie` | `Mot de passe oublié` | `Forgotten password` |
| `ui.mot_de_passe_oublie_2` | `Mot de passe oublié ?` | `Forgot your password?` |
| `ui.mot_de_passe_pour_desactiver` | `Mot de passe (pour désactiver)` | `Password (to disable)` |
| `ui.mot_de_passe_provisoire` | `Mot de passe provisoire` | `Temporary password` |
| `ui.musique_sur_un_nas_l_avance_et_le_precha` | `Musique sur un NAS : l'avance et le préchargement des morceaux suivants évitent les coupures quand le réseau ou le disque ralentit. Les morceaux s'enchaînent sans blanc (gapless) quand leur format est identique.` | `Music on a NAS: decoding ahead and preloading the next tracks avoid dropouts when the network or disk slows down. Tracks play gaplessly when their format is identical.` |
| `ui.navigateur` | `Navigateur` | `Browser` |
| `ui.ne_plus_utiliser` | `Ne plus utiliser` | `Stop using` |
| `ui.nom_affiche` | `Nom affiché` | `Display name` |
| `ui.nom_d_utilisateur` | `Nom d'utilisateur` | `Username` |
| `ui.nom_d_utilisateur_ou_email` | `Nom d'utilisateur ou email` | `Username or email` |
| `ui.notez_le_maintenant_il_ne_sera_plus_affi` | `Notez-le maintenant : il ne sera plus affiché.` | `Write it down now: it won't be shown again.` |
| `ui.nouveau_compte` | `Nouveau compte` | `New account` |
| `ui.nouveau_mot_de_passe` | `Nouveau mot de passe` | `New password` |
| `ui.original` | `Original` | `Original` |
| `ui.parametrique_avec_attenuation_automatiqu` | `Paramétrique, avec atténuation automatique pour ne jamais écrêter. Sans effet en DSD natif et en bit-perfect désactivé quand il agit.` | `Parametric, with automatic attenuation so it never clips. No effect on native DSD, and bit-perfect is off while it acts.` |
| `ui.passer_cette_etape` | `Passer cette étape` | `Skip this step` |
| `ui.peripherique_par_defaut_du_systeme` | `Périphérique par défaut du système` | `System default device` |
| `ui.position` | `Position` | `Position` |
| `ui.prechargement_en_memoire_mo` | `Préchargement en mémoire (Mo)` | `Memory preload (MB)` |
| `ui.profil_actif_sur_cet_appareil` | `Profil actif sur cet appareil` | `Active profile on this device` |
| `ui.profil_et_bibliotheque` | `Profil & bibliothèque` | `Profile & library` |
| `ui.profils` | `Profils` | `Profiles` |
| `ui.rapide` | `Rapide` | `Fast` |
| `ui.reechantillonneur` | `Rééchantillonneur` | `Resampler` |
| `ui.reglages_indisponibles` | `Réglages indisponibles.` | `Settings unavailable.` |
| `ui.reglages_profils_playlists_et_titres_aim` | `Réglages, profils, playlists et titres aimés dans un fichier JSON, pour passer d'un serveur à l'autre ou depuis RustMusic 0.5. Les morceaux sont retrouvés par chemin, sinon par leurs tags.` | `Settings, profiles, playlists and liked tracks in a JSON file, to move from one server to another or from RustMusic 0.5. Tracks are found by path, otherwise by their tags.` |
| `ui.reinitialisation_programmee_au_prochain` | `Réinitialisation programmée au prochain redémarrage.` | `Reset scheduled for the next restart.` |
| `ui.renvoyer_l_invitation` | `Renvoyer l'invitation` | `Resend the invitation` |
| `ui.restaurer` | `Restaurer` | `Restore` |
| `ui.retapez_le_meme_mot_de_passe` | `Retapez le même mot de passe` | `Type the same password again` |
| `ui.retirer_ce_dossier` | `Retirer ce dossier` | `Remove this folder` |
| `ui.retour_a_la_connexion` | `Retour à la connexion` | `Back to sign-in` |
| `ui.role` | `Rôle` | `Role` |
| `ui.saisissez_le_code_a_6_chiffres_de_votre` | `Saisissez le code à 6 chiffres de votre application d'authentification, ou un code de secours.` | `Enter the 6-digit code from your authenticator app, or a recovery code.` |
| `ui.sans_mot_de_passe_la_personne_recoit_une` | `Sans mot de passe, la personne reçoit une invitation par email pour choisir le sien. Avec, il est provisoire : elle le changera à sa première connexion.` | `Without a password, the person gets an email invitation to choose their own. With one, it is temporary: they will change it at first sign-in.` |
| `ui.sauvegarder_maintenant` | `Sauvegarder maintenant` | `Back up now` |
| `ui.sauvegardes` | `Sauvegardes` | `Backups` |
| `ui.scan` | `Scan` | `Scan` |
| `ui.scan_en_cours` | `Scan en cours…` | `Scanning…` |
| `ui.scannez_ce_qr_code_avec_votre_applicatio` | `Scannez ce QR code avec votre application, ou saisissez la clé :` | `Scan this QR code with your app, or enter the key:` |
| `ui.serveur_installe` | `Serveur installé !` | `Server installed!` |
| `ui.serveur_smtp` | `Serveur SMTP` | `SMTP server` |
| `ui.statistiques_indisponibles` | `Statistiques indisponibles.` | `Statistics unavailable.` |
| `ui.supprimer_les_dossiers_vides` | `Supprimer les dossiers vidés` | `Delete emptied folders` |
| `ui.tampon_materiel_ms_0_pilote` | `Tampon matériel (ms, 0 = pilote)` | `Hardware buffer (ms, 0 = driver)` |
| `ui.tout_modifier` | `Tout modifier` | `Edit all` |
| `ui.traduction` | `Traduction` | `Translation` |
| `ui.tres_haute_qualite` | `Très haute qualité` | `Very high quality` |
| `ui.une_restauration_sera_appliquee_au_proch` | `Une restauration sera appliquée au prochain redémarrage du serveur.` | `A restore will be applied at the next server restart.` |
| `ui.utilisateurs` | `Utilisateurs` | `Users` |
| `ui.verifiez_le_recapitulatif_l_installation` | `Vérifiez le récapitulatif : l'installation crée le compte, le profil et la bibliothèque, puis vous connecte.` | `Check the summary: the installation creates the account, profile and library, then signs you in.` |
| `ui.verifiez_votre_boite_mail` | `Vérifiez votre boîte mail` | `Check your inbox` |
| `ui.voir_la_publication` | `Voir la publication` | `View the release` |
| `ui.vos_donnees_restent_chez_vous_sur_votre` | `Vos données restent chez vous, sur votre propre serveur.` | `Your data stays with you, on your own server.` |
| `ui.votre_compte_est_cree_et_vous_etes_conne` | `Votre compte est créé et vous êtes connecté. Direction votre tableau de bord…` | `Your account is created and you are signed in. Heading to your dashboard…` |
| `ui.votre_identite_sur_ce_serveur` | `Votre identité sur ce serveur.` | `Your identity on this server.` |
| `ui.votre_mot_de_passe` | `Votre mot de passe` | `Your password` |
| `ui.votre_mot_de_passe_est_provisoire_choisi` | `Votre mot de passe est provisoire : choisissez-en un nouveau pour continuer.` | `Your password is temporary: choose a new one to continue.` |
| `ui.votre_serveur_musical_audiophile_est_pre` | `Votre serveur musical audiophile est presque prêt. Cet assistant configure l'essentiel en quelques étapes, comptez à peine deux minutes.` | `Your audiophile music server is almost ready. This wizard sets up the essentials in a few steps, barely two minutes.` |
| `ui.zoom_arriere` | `Zoom arrière` | `Zoom out` |
| `ui.zoom_avant` | `Zoom avant` | `Zoom in` |

#### `messages.ts` → `msg.*` (175 条键；en 块同键集；ru 块 175 条)

| 键（完整路径） | fr 原文（权威） | en 对照 |
| --- | --- | --- |
| `msg.8_caracteres_minimum` | `8 caractères minimum` | `8 characters minimum` |
| `msg.acoustique` | `Acoustique` | `Acoustic` |
| `msg.action_non_autorisee` | `Action non autorisée.` | `Action not allowed.` |
| `msg.actualiser` | `Actualiser` | `Refresh` |
| `msg.administrateur` | `Administrateur` | `Administrator` |
| `msg.affiche_dans_la_console_du_serveur_a_son` | `Affiché dans la console du serveur à son démarrage.` | `Shown in the server console at startup.` |
| `msg.afficher` | `Afficher` | `Show` |
| `msg.afficher_le_mot_de_passe` | `Afficher le mot de passe` | `Show password` |
| `msg.album` | `Album` | `Album` |
| `msg.analyse_de_p0` | `Analyse de {p0}` | `Scanning {p0}` |
| `msg.annee` | `Année` | `Year` |
| `msg.annuaire_apple_podcasts_abonnements_veri` | `Annuaire Apple Podcasts, abonnements, vérification des flux toutes les heures, téléchargements.` | `Apple Podcasts directory, subscriptions, hourly feed checks, downloads.` |
| `msg.annuaire_radio_browser_info_et_relais_de` | `Annuaire radio-browser.info et relais des flux vers le navigateur.` | `radio-browser.info directory and stream relay to the browser.` |
| `msg.annulation_impossible` | `Annulation impossible.` | `Could not cancel.` |
| `msg.appareil_inconnu` | `Appareil inconnu` | `Unknown device` |
| `msg.appareil_injoignable` | `Appareil injoignable.` | `Device unreachable.` |
| `msg.artiste` | `Artiste` | `Artist` |
| `msg.artiste_album` | `Artiste album` | `Artist album` |
| `msg.artiste_de_l_album` | `Artiste de l'album` | `Album artist` |
| `msg.attenuation_automatique` | ` · atténuation automatique` | ` · automatic attenuation` |
| `msg.au_moins_un_chiffre` | `Au moins un chiffre` | `At least one digit` |
| `msg.aucun_lecteur_choisi` | `Aucun lecteur choisi.` | `No player selected.` |
| `msg.aucune_piste` | `Aucune piste` | `No track` |
| `msg.aucune_pour_l_instant` | `Aucune pour l'instant` | `None yet` |
| `msg.bibliotheque` | `Bibliothèque` | `Library` |
| `msg.bienvenue` | `Bienvenue` | `Welcome` |
| `msg.bloquee` | `Bloquée` | `Blocked` |
| `msg.bon` | `Bon` | `Good` |
| `msg.ce_compte_n_a_pas_pu_etre_supprime` | `Ce compte n'a pas pu être supprimé.` | `This account could not be deleted.` |
| `msg.ce_lien_de_reinitialisation_est_incomple` | `Ce lien de réinitialisation est incomplet. Ouvrez celui reçu par email, ou demandez-en un nouveau.` | `This reset link is incomplete. Open the one received by email, or request a new one.` |
| `msg.ce_profil_n_a_pas_pu_etre_supprime` | `Ce profil n'a pas pu être supprimé.` | `This profile could not be deleted.` |
| `msg.cette_session_n_a_pas_pu_etre_revoquee` | `Cette session n'a pas pu être révoquée.` | `This session could not be revoked.` |
| `msg.chaine_de_renommages` | `chaîne de renommages` | `chain of renames` |
| `msg.champs_vides` | `champs vides` | `empty fields` |
| `msg.choisissez_d_abord_un_dossier` | `Choisissez d'abord un dossier.` | `Choose a folder first.` |
| `msg.choisissez_le_mot_de_passe_de_votre_comp` | `Choisissez le mot de passe de votre compte.` | `Choose your account password.` |
| `msg.classique` | `Classique` | `Classical` |
| `msg.cloche` | `Cloche` | `Peak` |
| `msg.code_deja_utilise` | `code déjà utilisé` | `code already used` |
| `msg.commentaire` | `Commentaire` | `Comment` |
| `msg.compositeur` | `Compositeur` | `Composer` |
| `msg.compte_administrateur` | `Compte administrateur` | `Administrator account` |
| `msg.compte_cree_p0_changera_son_mot_de_passe` | `Compte créé : {p0} changera son mot de passe à la première connexion.` | `Account created: {p0} will change their password at first sign-in.` |
| `msg.compte_cree_une_invitation_est_partie_a` | `Compte créé : une invitation est partie à {p0}.` | `Account created: an invitation was sent to {p0}.` |
| `msg.compte_desactive` | `compte désactivé` | `account disabled` |
| `msg.compte_enregistre` | `Compte enregistré.` | `Account saved.` |
| `msg.compte_pret` | `Compte prêt` | `Account ready` |
| `msg.compte_verrouille` | `compte verrouillé` | `account locked` |
| `msg.contraste_eleve` | `Contraste élevé` | `High contrast` |
| `msg.creation_du_compte` | `Création du compte` | `Account creation` |
| `msg.creer_le_profil` | `Créer le profil` | `Create the profile` |
| `msg.deconnecter_toutes_les_applications_de_c` | `Déconnecter toutes les applications de ce profil ?` | `Disconnect all apps from this profile?` |
| `msg.deja_dans_la_bibliotheque` | `déjà dans la bibliothèque` | `already in the library` |
| `msg.destination_deja_prise` | `destination déjà prise` | `destination already taken` |
| `msg.deux_fichiers_vers_le_meme_nom` | `deux fichiers vers le même nom` | `two files to the same name` |
| `msg.diffusez_sur_tous_vos_appareils` | `Diffusez sur tous vos appareils.` | `Stream to all your devices.` |
| `msg.disque` | `Disque` | `Disc` |
| `msg.disques` | `Disques` | `Discs` |
| `msg.dossiers_musicaux` | `Dossiers musicaux` | `Music folders` |
| `msg.douteux` | `douteux` | `doubtful` |
| `msg.ecarte` | `écarté` | `rejected` |
| `msg.echouee` | `Échouée` | `Failed` |
| `msg.ecriture_des_tags` | `Écriture des tags` | `Writing tags` |
| `msg.ecriture_impossible` | `Écriture impossible.` | `Could not write.` |
| `msg.electronique` | `Électronique` | `Electronic` |
| `msg.email_de_test_envoye_a_p0` | `Email de test envoyé à {p0}.` | `Test email sent to {p0}.` |
| `msg.enregistre` | `Enregistré` | `Saved` |
| `msg.enregistrement_impossible` | `Enregistrement impossible.` | `Could not save.` |
| `msg.enregistrer` | `Enregistrer` | `Save` |
| `msg.episode_illisible` | `Épisode illisible.` | `Unreadable episode.` |
| `msg.etat_du_serveur_indisponible_session_exp` | `État du serveur indisponible (session expirée ?)` | `Server state unavailable (session expired?)` |
| `msg.excellent` | `Excellent` | `Excellent` |
| `msg.facultatif_vide_invitation_par_email` | `Facultatif : vide = invitation par email.` | `Optional: empty = email invitation.` |
| `msg.faible` | `Faible` | `Weak` |
| `msg.fichiers_renommes` | `{p0} fichier(s) renommé(s){p1}. Annulable depuis le journal.` | `{p0} file(s) renamed{p1}. Can be undone from the log.` |
| `msg.finalisation` | `Finalisation` | `Finishing` |
| `msg.format_non_reinscriptible` | `Format non réinscriptible` | `Format cannot be rewritten` |
| `msg.gain` | `Gain` | `Gain` |
| `msg.genre` | `Genre` | `Genre` |
| `msg.identifiant_inconnu` | `identifiant inconnu` | `unknown login` |
| `msg.image_refusee` | `Image refusée.` | `Image refused.` |
| `msg.image_refusee_jpeg_png_webp_20_mo_au_plu` | `Image refusée (JPEG, PNG, WebP ; 20 Mo au plus).` | `Image refused (JPEG, PNG, WebP; 20 MB max).` |
| `msg.image_refusee_jpeg_png_webp_ou_gif_5_mo` | `Image refusée : JPEG, PNG, WebP ou GIF, 5 Mo au plus.` | `Image refused: JPEG, PNG, WebP or GIF, 5 MB max.` |
| `msg.import` | `Import` | `Import` |
| `msg.import_impossible` | `Import impossible.` | `Import failed.` |
| `msg.import_termine` | `Import terminé` | `Import complete` |
| `msg.impossible_de_contacter_le_serveur` | `Impossible de contacter le serveur.` | `Cannot reach the server.` |
| `msg.inchange` | `Inchangé` | `Unchanged` |
| `msg.invitation_renvoyee_a_p0` | `Invitation renvoyée à {p0}.` | `Invitation resent to {p0}.` |
| `msg.jazz` | `Jazz` | `Jazz` |
| `msg.l_adresse_a_laquelle_vos_utilisateurs_ou` | `L'adresse à laquelle vos utilisateurs ouvrent RustMusic : elle sert aux liens envoyés par email.` | `The address where your users open RustMusic: used for links sent by email.` |
| `msg.l_invitation_n_a_pas_pu_partir` | `L'invitation n'a pas pu partir.` | `The invitation could not be sent.` |
| `msg.la_bibliotheque` | `la bibliothèque` | `the library` |
| `msg.laissez_vide_pour_garder_le_mot_de_passe` | `Laissez vide pour garder le mot de passe enregistré.` | `Leave empty to keep the saved password.` |
| `msg.le_nom_affiche_sur_votre_reseau_et_vos_a` | `Le nom affiché sur votre réseau et vos appareils DLNA.` | `The name shown on your network and DLNA devices.` |
| `msg.le_profil_porte_vos_favoris_playlists_et` | `Le profil porte vos favoris, playlists et historique.` | `The profile holds your favourites, playlists and history.` |
| `msg.le_serveur_ne_repond_pas_reessayez_dans` | `Le serveur ne répond pas. Réessayez dans un instant.` | `The server is not responding. Try again in a moment.` |
| `msg.lecture_bit_perfect_sans_conversion` | `Lecture bit-perfect, sans conversion.` | `Bit-perfect playback, without conversion.` |
| `msg.lecture_des_tags_impossible` | `Lecture des tags impossible.` | `Could not read the tags.` |
| `msg.lecture_impossible_de_ce_morceau` | `Lecture impossible de ce morceau.` | `Cannot play this track.` |
| `msg.les_lyrics_defilent_en_temps_reel` | `Les lyrics défilent en temps réel.` | `Lyrics scroll in real time.` |
| `msg.lettres_chiffres_tirets_et_underscores` | `Lettres, chiffres, tirets et underscores.` | `Letters, digits, dashes and underscores.` |
| `msg.loudness` | `Loudness` | `Loudness` |
| `msg.ma_musique` | `Ma musique` | `My music` |
| `msg.majuscules_et_minuscules` | `Majuscules et minuscules` | `Upper and lower case` |
| `msg.masquer_le_mot_de_passe` | `Masquer le mot de passe` | `Hide password` |
| `msg.mauvais_code` | `mauvais code` | `wrong code` |
| `msg.mauvais_mot_de_passe` | `mauvais mot de passe` | `wrong password` |
| `msg.melangez_majuscules_chiffres_et_caracter` | `Mélangez majuscules, chiffres et caractères spéciaux.` | `Mix upper case, digits and special characters.` |
| `msg.mot_de_passe_change_vos_autres_appareils` | `Mot de passe changé. Vos autres appareils ont été déconnectés.` | `Password changed. Your other devices have been signed out.` |
| `msg.mot_de_passe_modifie` | `Mot de passe modifié` | `Password changed` |
| `msg.motif_invalide` | `Motif invalide.` | `Invalid pattern.` |
| `msg.moyen` | `Moyen` | `Fair` |
| `msg.nettoyage_impossible` | `Nettoyage impossible.` | `Cleaning failed.` |
| `msg.neutre` | `Neutre` | `Flat` |
| `msg.nom_vide` | `nom vide` | `empty name` |
| `msg.nouveau_mot_de_passe` | `Nouveau mot de passe` | `New password` |
| `msg.nouveau_profil` | `Nouveau profil` | `New profile` |
| `msg.operation_impossible` | `Opération impossible.` | `Operation failed.` |
| `msg.ordinateur` | `Ordinateur` | `Computer` |
| `msg.p0_dossier_s_le_scan_demarrera_depuis_le` | `{p0} dossier(s) — le scan démarrera depuis le tableau de bord.` | `{p0} folder(s) — the scan will start from the dashboard.` |
| `msg.p0_echec_s` | `, {p0} échec(s)` | `, {p0} failure(s)` |
| `msg.p0_fichier_s_non_modifie_s_p1` | `{p0} fichier(s) non modifié(s) : {p1}` | `{p0} file(s) not modified: {p1}` |
| `msg.p0_fichier_s_restaure_s` | `{p0} fichier(s) restauré(s).` | `{p0} file(s) restored.` |
| `msg.paroles_synchronisees` | `Paroles synchronisées` | `Synced lyrics` |
| `msg.piste` | `Piste` | `Track` |
| `msg.piste_cue` | `piste d'une feuille CUE : son fichier contient tout l'album` | `CUE sheet track: its file holds the whole album` |
| `msg.piste_image_sacd` | `piste d'une image SACD : déplacez l'image (.iso) entière` | `SACD image track: move the whole image (.iso)` |
| `msg.pistes` | `Pistes` | `Tracks` |
| `msg.plateau_bas` | `Plateau bas` | `Low shelf` |
| `msg.plateau_haut` | `Plateau haut` | `High shelf` |
| `msg.podcasts` | `Podcasts` | `Podcasts` |
| `msg.prereglage_illisible` | `Préréglage illisible.` | `Unreadable preset.` |
| `msg.presentation_du_serveur` | `Présentation du serveur` | `Server overview` |
| `msg.pret_a_ecouter` | `Prêt à écouter` | `Ready to listen` |
| `msg.profil_d_ecoute` | `Profil d'écoute` | `Listening profile` |
| `msg.radios` | `Radios` | `Radios` |
| `msg.rangement` | `Rangement` | `Reorganising` |
| `msg.recherche_des_fichiers` | `Recherche des fichiers` | `Looking for files` |
| `msg.reglages_enregistres` | `Réglages enregistrés.` | `Settings saved.` |
| `msg.renommage` | `Renommage` | `Renaming` |
| `msg.renommage_impossible` | `Renommage impossible.` | `Renaming failed.` |
| `msg.reprend_le_nom_du_compte_etape_passee` | `Reprend le nom du compte (étape passée).` | `Uses the account name (step skipped).` |
| `msg.restaurer_p0_la_base_actuelle_sera_rempl` | `Restaurer « {p0} » ? La base actuelle sera remplacée au prochain redémarrage du serveur (elle est gardée en copie).` | `Restore "{p0}"? The current database will be replaced at the next server restart (a copy is kept).` |
| `msg.retirer_p0_ses_morceaux_quittent_la_bibl` | `Retirer « {p0} » ? Ses morceaux quittent la bibliothèque (les fichiers restent sur le disque).` | `Remove "{p0}"? Its tracks leave the library (the files stay on disk).` |
| `msg.reussie` | `Réussie` | `Successful` |
| `msg.revoquer` | `Révoquer` | `Revoke` |
| `msg.rien_en_lecture` | `Rien en lecture` | `Nothing playing` |
| `msg.rock` | `Rock` | `Rock` |
| `msg.sans_email` | `sans email` | `no email` |
| `msg.se_deconnecter` | `Se déconnecter` | `Sign out` |
| `msg.sert_a_recuperer_votre_compte` | `Sert à récupérer votre compte. Reste confidentiel.` | `Used to recover your account. Kept private.` |
| `msg.serveur` | `Serveur` | `Server` |
| `msg.station_injoignable` | `Station injoignable.` | `Station unreachable.` |
| `msg.supprimer_le_compte_p0` | `Supprimer le compte « {p0} » ? Ses sessions sont fermées et ses profils sont supprimés pour de bon, avec leurs bibliothèques, playlists, titres aimés et épisodes téléchargés. Vos fichiers de musique ne sont pas touchés.` | `Delete the account "{p0}"? Its sessions are closed and its profiles are deleted for good, with their libraries, playlists, liked tracks and downloaded episodes. Your music files are not touched.` |
| `msg.supprimer_le_compte_profil_origine` | `Ce compte possède le profil d'origine du serveur, qui ne peut pas être supprimé : ce profil et son contenu passeront à votre compte.` | `This account owns the server's original profile, which cannot be deleted: that profile and its content will move to your account.` |
| `msg.supprimer_le_profil_p0_ses_bibliotheques` | `Supprimer le profil « {p0} » ? Ses bibliothèques, playlists et favoris seront supprimés.` | `Delete the profile "{p0}"? Its libraries, playlists and favourites will be deleted.` |
| `msg.sur` | `sûr` | `sure` |
| `msg.tags` | `Tags` | `Tags` |
| `msg.tags_piste_cue` | `Piste d'une feuille CUE : ses tags viennent de la feuille, ils ne se modifient pas ici` | `CUE sheet track: its tags come from the sheet and cannot be edited here` |
| `msg.theme_clair` | `Thème clair` | `Light theme` |
| `msg.theme_du_systeme` | `Thème du système` | `System theme` |
| `msg.theme_sombre` | `Thème sombre` | `Dark theme` |
| `msg.titre` | `Titre` | `Title` |
| `msg.tout_effacer_au_prochain_redemarrage_com` | `Tout effacer au prochain redémarrage : comptes, bibliothèques, playlists, réglages ? Une sauvegarde est prise avant.` | `Erase everything at the next restart: accounts, libraries, playlists, settings? A backup is taken first.` |
| `msg.trop_faible` | `Trop faible` | `Too weak` |
| `msg.un_caractere_special` | `Un caractère spécial` | `One special character` |
| `msg.un_compte_vous_a_ete_cree_choisissez_vot` | `Un compte vous a été créé : choisissez votre mot de passe.` | `An account was created for you: choose your password.` |
| `msg.un_nouveau_mot_de_passe_remplace_l_ancie` | `Un nouveau mot de passe remplace l'ancien : les applications déjà connectées devront le saisir.` | `A new password replaces the old one: already connected apps will need to enter it.` |
| `msg.valeurs_multiples` | `(valeurs multiples)` | `(multiple values)` |
| `msg.voix` | `Voix` | `Vocal` |
| `msg.vos_couches_multicanales_prises_en_charg` | `Vos couches multicanales prises en charge.` | `Your multichannel layers supported.` |
| `msg.votre_mot_de_passe_est_enregistre_vous_p` | `Votre mot de passe est enregistré : vous pouvez vous connecter.` | `Your password is saved: you can sign in.` |
| `msg.votre_nouveau_mot_de_passe_est_enregistr` | `Votre nouveau mot de passe est enregistré. Par sécurité, toutes vos sessions ont été fermées : reconnectez-vous.` | `Your new password is saved. For security, all your sessions have been closed: sign in again.` |
| `msg.vous_pourrez_la_creer_plus_tard_dans_les` | `Vous pourrez la créer plus tard dans les réglages.` | `You can create it later in the settings.` |

#### `errors.ts` → `errors.*` (117 条键；en 块同键集；ru 块 117 条)

| 键（完整路径） | fr 原文（权威） | en 对照 |
| --- | --- | --- |
| `errors.account_disabled` | `Ce compte est désactivé. Contactez l'administrateur du serveur.` | `This account is disabled. Contact the server administrator.` |
| `errors.account_email_missing` | `Votre compte n'a pas d'adresse email.` | `Your account has no email address.` |
| `errors.account_email_required` | `Saisissez l'adresse email de votre compte.` | `Enter your account's email address.` |
| `errors.account_locked` | `Trop de tentatives échouées : compte verrouillé, réessayez dans quelques minutes.` | `Too many failed attempts: account locked, try again in a few minutes.` |
| `errors.album_not_found` | `Album introuvable.` | `Album not found.` |
| `errors.album_nothing_to_reunite` | `Cet album n'a pas été séparé.` | `This album has not been split.` |
| `errors.artist_check_running` | `Une vérification est déjà en cours.` | `A check is already running.` |
| `errors.artist_name_not_doubtful` | `Ce nom ne ressemble pas à plusieurs artistes.` | `This name doesn't look like several artists.` |
| `errors.backup_name_invalid` | `Nom de sauvegarde invalide.` | `Invalid backup name.` |
| `errors.batch_already_undone` | `Ce lot a déjà été annulé.` | `This batch has already been undone.` |
| `errors.color_missing` | `Choisissez une couleur.` | `Choose a color.` |
| `errors.conversions_busy` | `Trop de conversions en cours, réessayez dans un instant.` | `Too many conversions in progress, try again in a moment.` |
| `errors.cover_fetch_running` | `Une recherche de pochettes est déjà en cours.` | `A cover search is already running.` |
| `errors.cover_source_refused` | `L'image doit venir d'une source de pochettes (Deezer, Cover Art Archive).` | `The image must come from a cover source (Deezer, Cover Art Archive).` |
| `errors.credentials_invalid` | `Identifiant ou mot de passe incorrect.` | `Incorrect username or password.` |
| `errors.cue_track_read_only` | `Cette piste vient d'une feuille CUE : ses tags sont en lecture seule, son fichier contient tout l'album.` | `This track comes from a CUE sheet: its tags are read-only, its file holds the whole album.` |
| `errors.current_password_incorrect` | `Mot de passe actuel incorrect.` | `Current password is incorrect.` |
| `errors.destination_outside_library` | `Destination hors des dossiers de la bibliothèque.` | `Destination outside the library folders.` |
| `errors.display_name_length` | `Le nom affiché doit faire entre 2 et 128 caractères.` | `The display name must be between 2 and 128 characters.` |
| `errors.dlna_name_empty` | `Le nom du serveur DLNA ne peut pas être vide.` | `The DLNA server name cannot be empty.` |
| `errors.download_format_unknown` | `Format de téléchargement : original, auto, flac ou aac.` | `Download format: original, auto, flac or aac.` |
| `errors.email_invalid` | `Cette adresse email n'est pas valide.` | `This email address is not valid.` |
| `errors.email_missing` | `L'adresse email est obligatoire.` | `The email address is required.` |
| `errors.email_taken` | `Cette adresse email est déjà utilisée.` | `This email address is already in use.` |
| `errors.feed_url_invalid` | `Adresse de flux invalide ou injoignable.` | `Invalid or unreachable feed address.` |
| `errors.file_missing` | `Aucun fichier reçu.` | `No file received.` |
| `errors.file_not_image` | `Ce fichier n'est pas une image.` | `This file is not an image.` |
| `errors.file_too_large_2mb` | `Fichier trop volumineux (2 Mo au plus).` | `File too large (2 MB max).` |
| `errors.file_too_large_5mb` | `Fichier trop volumineux (5 Mo au plus).` | `File too large (5 MB max).` |
| `errors.folder_missing` | `Ce dossier n'existe pas.` | `This folder does not exist.` |
| `errors.folder_missing_on_server` | `Ce dossier n'existe pas sur le serveur.` | `This folder does not exist on the server.` |
| `errors.folder_not_found` | `Dossier introuvable.` | `Folder not found.` |
| `errors.folder_outside_library` | `Ce dossier n'est pas dans la bibliothèque.` | `This folder is not in the library.` |
| `errors.generic_400` | `Demande refusée par le serveur.` | `The server refused the request.` |
| `errors.generic_404` | `Élément introuvable sur le serveur.` | `Item not found on the server.` |
| `errors.generic_409` | `Action impossible dans l'état actuel.` | `This action is not possible right now.` |
| `errors.generic_500` | `L'opération a échoué sur le serveur. Le détail est dans son journal.` | `The operation failed on the server. Details are in its log.` |
| `errors.generic_503` | `Service momentanément indisponible, réessayez plus tard.` | `Service temporarily unavailable, try again later.` |
| `errors.image_download_failed` | `Téléchargement de l'image impossible.` | `The image could not be downloaded.` |
| `errors.image_empty` | `L'image est vide.` | `The image is empty.` |
| `errors.image_missing` | `Aucune image reçue.` | `No image received.` |
| `errors.image_not_found` | `Image introuvable.` | `Image not found.` |
| `errors.image_too_large` | `Image trop lourde.` | `Image too large.` |
| `errors.image_too_large_20mb` | `Image trop lourde (20 Mo au plus).` | `Image too large (20 MB max).` |
| `errors.image_url_refused` | `Adresse d'image refusée : seules les images publiques en https sont acceptées.` | `Image address refused: only public https images are accepted.` |
| `errors.import_running` | `Un import est déjà en cours.` | `An import is already running.` |
| `errors.last_admin` | `Le serveur doit garder au moins un administrateur.` | `The server must keep at least one administrator.` |
| `errors.lastfm_key_missing` | `Clé d'API Last.fm manquante.` | `Missing Last.fm API key.` |
| `errors.library_name_length` | `Le nom de la bibliothèque doit faire entre 2 et 64 caractères.` | `The library name must be between 2 and 64 characters.` |
| `errors.library_no_folder` | `Aucun dossier enregistré dans cette bibliothèque.` | `No folder registered in this library.` |
| `errors.library_scan_running` | `Une analyse de bibliothèque est déjà en cours.` | `A library scan is already running.` |
| `errors.listenbrainz_token_refused` | `Jeton ListenBrainz refusé.` | `ListenBrainz token refused.` |
| `errors.login_required` | `Saisissez votre nom d'utilisateur ou votre email.` | `Enter your username or email.` |
| `errors.lyrics_cue_track` | `Cette piste vient d'une feuille CUE : elle n'a pas de fichier de paroles à elle.` | `This track comes from a CUE sheet: it has no lyrics file of its own.` |
| `errors.lyrics_format_unknown` | `Format de paroles inconnu.` | `Unknown lyrics format.` |
| `errors.lyrics_image_track` | `Cette piste fait partie d'une image disque : elle n'a pas de fichier de paroles à elle.` | `This track is part of a disc image: it has no lyrics file of its own.` |
| `errors.lyrics_lrclib_unreachable` | `LRCLIB ne répond pas, réessayez plus tard.` | `LRCLIB is not responding, try again later.` |
| `errors.lyrics_nothing_to_save` | `Pas de paroles de LRCLIB à enregistrer pour ce morceau.` | `No LRCLIB lyrics to save for this track.` |
| `errors.lyrics_write_refused` | `Impossible d'écrire le fichier de paroles à côté du morceau : le dossier est peut-être en lecture seule.` | `Could not write the lyrics file next to the track: the folder may be read-only.` |
| `errors.mail_from_invalid` | `Adresse d'expédition invalide (ex : RustMusic <musique@exemple.com>).` | `Invalid sender address (e.g. RustMusic <music@example.com>).` |
| `errors.music_folder_required` | `Ajoutez au moins un dossier musical.` | `Add at least one music folder.` |
| `errors.name_empty` | `Le nom ne peut pas être vide.` | `The name cannot be empty.` |
| `errors.name_length_1_128` | `Le nom doit faire entre 1 et 128 caractères.` | `The name must be between 1 and 128 characters.` |
| `errors.name_length_2_64` | `Le nom doit faire entre 2 et 64 caractères.` | `The name must be between 2 and 64 characters.` |
| `errors.no_common_format` | `Aucun format commun : le lecteur doit lire au moins le FLAC, le WAVE ou l'AAC.` | `No common format: the player must support at least FLAC, WAVE or AAC.` |
| `errors.own_account_delete` | `Vous ne pouvez pas supprimer votre propre compte.` | `You cannot delete your own account.` |
| `errors.own_admin_rights` | `Vous ne pouvez pas retirer vos propres droits d'administrateur.` | `You cannot remove your own administrator rights.` |
| `errors.pairing_apps_only` | `L'appairage est réservé aux applications RustMusic.` | `Pairing is reserved for RustMusic apps.` |
| `errors.pairing_code_unknown` | `Code inconnu ou expiré : générez-en un nouveau.` | `Unknown or expired code: generate a new one.` |
| `errors.password_incorrect` | `Mot de passe incorrect.` | `Incorrect password.` |
| `errors.password_length` | `Le mot de passe doit contenir entre 8 et 128 caractères.` | `The password must be between 8 and 128 characters.` |
| `errors.password_required` | `Saisissez votre mot de passe.` | `Enter your password.` |
| `errors.playlist_format_invalid` | `Format : m3u8 ou m3u.` | `Format: m3u8 or m3u.` |
| `errors.playlist_no_match` | `Aucun titre retrouvé dans la bibliothèque : la playlist n'a pas été créée.` | `No track found in the library: the playlist was not created.` |
| `errors.playlist_not_found` | `Playlist introuvable.` | `Playlist not found.` |
| `errors.podcast_cleanup_unknown` | `Délai de ménage inconnu.` | `Unknown cleanup delay.` |
| `errors.podcast_play_mode_unknown` | `Mode de lecture inconnu.` | `Unknown playback mode.` |
| `errors.podcast_refresh_unknown` | `Fréquence inconnue.` | `Unknown frequency.` |
| `errors.podcast_speed_range` | `La vitesse va de 0,75 à 2.` | `Speed ranges from 0.75 to 2.` |
| `errors.port_range` | `Choisissez un port entre 1024 et 65535.` | `Choose a port between 1024 and 65535.` |
| `errors.portrait_fetch_running` | `Une recherche de portraits est déjà en cours.` | `A portrait search is already running.` |
| `errors.profile_icon_unknown` | `Cette icône n'existe pas.` | `This icon does not exist.` |
| `errors.profile_name_length` | `Le nom du profil doit faire entre 2 et 64 caractères.` | `The profile name must be between 2 and 64 characters.` |
| `errors.profile_not_deletable` | `Ce profil ne peut pas être supprimé.` | `This profile cannot be deleted.` |
| `errors.public_url_invalid` | `Adresse invalide : elle doit commencer par http:// ou https://.` | `Invalid address: it must start with http:// or https://.` |
| `errors.radios_disabled` | `Les radios sont désactivées.` | `Radios are disabled.` |
| `errors.reset_link_invalid` | `Ce lien est invalide ou a expiré. Demandez-en un nouveau.` | `This link is invalid or has expired. Request a new one.` |
| `errors.role_missing` | `Choisissez un rôle.` | `Choose a role.` |
| `errors.server_name_length` | `Le nom du serveur doit faire entre 2 et 64 caractères.` | `The server name must be between 2 and 64 characters.` |
| `errors.server_url_invalid` | `Adresse du serveur invalide.` | `Invalid server address.` |
| `errors.setting_name_invalid` | `Nom de préférence invalide.` | `Invalid preference name.` |
| `errors.setting_value_too_long` | `8192 caractères au plus.` | `8192 characters max.` |
| `errors.settings_too_many` | `100 préférences au plus par envoi.` | `100 preferences max per request.` |
| `errors.smtp_host_missing` | `Saisissez le nom du serveur SMTP (ex : smtp.exemple.com).` | `Enter the SMTP server name (e.g. smtp.example.com).` |
| `errors.smtp_not_configured` | `Enregistrez d'abord le serveur SMTP et l'adresse d'expédition.` | `Save the SMTP server and sender address first.` |
| `errors.smtp_port_range` | `Le port doit être compris entre 1 et 65535 (587 ou 465 le plus souvent).` | `The port must be between 1 and 65535 (usually 587 or 465).` |
| `errors.smtp_user_too_long` | `L'identifiant SMTP ne doit pas dépasser 255 caractères.` | `The SMTP username must not exceed 255 characters.` |
| `errors.split_needs_two_albums` | `Il faut au moins deux albums.` | `At least two albums are needed.` |
| `errors.split_undo_expired` | `Cette séparation ne peut plus être annulée. Utilisez « Réunir les albums ».` | `This split can no longer be undone. Use “Merge the albums back”.` |
| `errors.station_already_favorite` | `Ce flux est déjà dans vos radios favorites.` | `This stream is already in your favorite radios.` |
| `errors.station_unreachable` | `Flux de la station injoignable.` | `Station stream unreachable.` |
| `errors.stream_url_invalid` | `Flux de la station invalide.` | `Invalid station stream.` |
| `errors.totp_code_incorrect` | `Code incorrect : vérifiez l'heure de votre téléphone.` | `Incorrect code: check your phone's clock.` |
| `errors.track_not_in_library` | `Ce morceau n'est pas en bibliothèque.` | `This track is not in the library.` |
| `errors.track_reference_missing` | `Aucun morceau désigné.` | `No track specified.` |
| `errors.transcode_cache_dir_relative` | `Le dossier du cache doit être un chemin absolu.` | `The cache folder must be an absolute path.` |
| `errors.transcode_cache_dir_unwritable` | `Le serveur ne peut pas créer ce dossier ou y écrire.` | `The server cannot create this folder or write to it.` |
| `errors.transcode_cache_entry_evicted` | `Le fichier converti vient d'être retiré du cache, réessayez.` | `The converted file was just removed from the cache, try again.` |
| `errors.transcode_cache_entry_not_found` | `Fichier converti introuvable.` | `Converted file not found.` |
| `errors.transcode_cache_size_too_large` | `Taille maximale trop grande.` | `Maximum size too large.` |
| `errors.transcode_cache_starting` | `Le cache des conversions démarre, réessayez dans un instant.` | `The conversion cache is starting, try again in a moment.` |
| `errors.transcode_parallel_out_of_range` | `Conversions simultanées : de 1 à 64.` | `Simultaneous conversions: from 1 to 64.` |
| `errors.two_factor_code_invalid` | `Code incorrect ou expiré. Reconnectez-vous si le problème persiste.` | `Incorrect or expired code. Sign in again if the problem persists.` |
| `errors.two_factor_code_used` | `Ce code a déjà servi. Attendez le suivant dans votre application.` | `This code has already been used. Wait for the next one in your app.` |
| `errors.user_email_missing` | `Ce compte n'a pas d'adresse email.` | `This account has no email address.` |
| `errors.username_format` | `3 à 64 caractères : lettres, chiffres, tirets et underscores.` | `3 to 64 characters: letters, digits, hyphens and underscores.` |
| `errors.username_taken` | `Ce nom d'utilisateur est déjà pris.` | `This username is already taken.` |

## 5. 复数规则、`$tc` 与动态拼接键

### 5.1 `plural.ts` 精确规则

- `WITH_FORMS = new Set(["ru"])`：只有 `ru` 使用 `_one`/`_few`/`_many`；**`zh` 不在集合内**，走简单分支。
- `pluralKey(lang, n, one, other, has, zeroIsOne = false)`：
  - 非 `ru`：`n === 1 || (zeroIsOne && n === 0) ? one : other`（即 `0` 除 `zeroIsOne=true` 外取 other；中文与现有 5 种语言一致，`_one` 仅用于 1，`_one` 与 `_n` 可同值）。
  - `ru`：`n === 1 && one !== other` 直接返回 `one`；否则按 `new Intl.PluralRules(lang).select(n)` 得 `one`/`few`/`many`，若 `${other}_${kind}` 存在则返回它；`kind==='one'` 时退回 `one`；其余返回 `other`。
- `tc` (`i18n.ts:118-123`)：`$tc(n, one, other, params = {}, zeroIsOne = false)` → `$t(pluralKey(...), { n: n.toLocaleString($lang), ...params })`；`has` 由 `hasOwn` 检查当前语言（含 4 个 TS 字典与当前 JSON，不回退 fr）；`{n}` 默认填 `n.toLocaleString($lang)`，显式传入的 `params.n` 覆盖（常见 `formatNumber(n)`）。
- `$t` 查找顺序 (`i18n.ts:92-106`)：`SERVER_STRINGS[$lang]` → `UI_STRINGS[$lang]` → `MESSAGE_STRINGS[$lang]` → `ERROR_STRINGS[$lang]` → `UI_STRINGS.fr` → `MESSAGE_STRINGS.fr` → `ERROR_STRINGS.fr` → `$dictionaries[$lang]` → `SERVER_STRINGS.fr` → `$dictionaries.fr` → 原键名；随后替换 `/\{(\w+)\}/g` 中 `name in params` 的占位符。
- 测试约束：`catalogs.test.ts:38-48` 仅允许 ru 多出 `_(one|few|many)` 键；`zh` 不得新增任何 en.json 之外的键，且所有字符串非空、占位符与 en 一致（除 `{n}`）。`errors.test.ts` 校验 117 个错误码覆盖。

### 5.2 `$tc` 用法要点

- 约 100+ 处调用，多为 `$tc(n, "<group>.<stem>_one", "<group>.<stem>_n"[, params[, zeroIsOne]])`；命名后缀混用 `_n` / `_many` / `_other` / `count`（如 `filters.n_tracks_one`/`filters.n_tracks`、`settings.modified_one`/`settings.modified_many`、`tags.changed_one`/`tags.changed_other`、`mini.past_one`/`mini.past_count`、`workshop.pending_file`/`workshop.pending_files`）。
- `zeroIsOne=true` 的调用点：`stats/+page.svelte:240`、`library/[id]/stats/+page.svelte:187`、`library/[id]/tags/+page.svelte:113`、`account/settings/transcode-cache/+page.svelte:143`、`account/settings/+layout.svelte:150`、`player/QueueTab.svelte:81,118,145`。
- 动态 `$tc`：`account/settings/storage/+page.svelte:39` `nb = (n, cle) => $tc(n, `${cle}_one`, `${cle}_n`)`，仅传 `settings.backup_playlists`、`settings.import_done_found`、`settings.import_done_missing`（:253-255）；`FoundPlaylistsAction.ts:21` `$tc(n, `found_playlists.${key}_one`, `found_playlists.${key}_n`, ...)`。
- 特殊手动复数：`SmartPlaylistPopin.svelte:371` 直接 `new Intl.PluralRules($lang).select(compte)` 加 `$t('smart.matching_one')`（zh 的 `one` 分类为 `other`，不会走此分支）。

### 5.3 动态拼接键与可枚举取值集合

| 模板（源码位置） | 可枚举取值（来源：代码常量 / en.json 键） |
| --- | --- |
| `quality_view.tier_${k}` (`utils/quality.ts:6,21` `QualityTierKey`/`QUALITY_TIERS`；`quality/+page.svelte:32`、`quality/[tier]/+page.svelte:50`、`genres/+page.svelte:99`、`listFilters.ts:63`、`TierCards.svelte:31`) | `dsd`, `hires`, `cd`, `high`, `standard`, `unknown` → 6 键 `quality_view.tier_*`（`utils/versions.ts:39` 另硬编码 `tier_dsd`/`tier_hires`/`tier_cd`） |
| `quality_view.rule_${k}` (`quality/[tier]/+page.svelte`, `quality/+page.svelte`) | 同上 6 个 tier：`cd`, `dsd`, `high`, `hires`, `standard`, `unknown` → 6 键 |
| `radios.genre_${g ?? "all"}` (`routes/(app)/radios/+page.svelte:69,177` `GENRES`) | `all`(null), `news`, `pop`, `rock`, `jazz`, `classical`, `electronic`, `dance`, `hiphop`, `chillout`, `talk`, `oldies` → 12 键 `radios.genre_*` |
| `guide.step_${e.cle}_title` / `_short` / `_desc` (`account/settings/guide/+page.svelte:29,48,82,120,123,141` `ETAPES`) | 5 步：`file`, `decode`, `dsp`, `mixer`, `dac` → `guide.step_<cle>_title`, `_short`, `_desc` 各 5 条；另有 `guide.step_mixer_bypassed`、`guide.step_mixer_desc_exclusive`（共 17 键） |
| `guide.mode_${m.id}_${c}` / `_for` (`guide/+page.svelte:37,171,175,180` `MODES`) | `m.id ∈ {shared, exclusive}`；模板取 `plus`/`moins` 列表：`shared_pro1`, `shared_pro2`, `shared_con1`, `exclusive_pro1`, `exclusive_pro2`, `exclusive_con1`, `exclusive_con2`（`shared_con2` 不存在）+ `guide.mode_shared_for`, `guide.mode_exclusive_for` = 9 键 |
| `guide.result_${mode}` (`guide/+page.svelte`) | `shared`, `exclusive` → 2 键 |
| `glossary.${id}.name` / `.short` / `.long` (`lib/config/glossary.ts:2` `TERMES`；`Term.svelte`, `helpText.ts`, `guide/+page.svelte`) | 12 术语：`dac`, `pcm`, `sample_rate`, `bit_depth`, `dsd`, `dop`, `shared`, `exclusive`, `resampling`, `dsp`, `replay_gain`, `bit_perfect` → 36 键 + `glossary.more`；翻译内含 `[[term|label]]` 标记（`utils/helpText.ts:4` 用 `/\[\[([a-z_]+)\|([^\]]+)\]\]/` 解析，12 个 term id 均合法） |
| `versions.policy_${p}` / `_desc` (`general/+page.svelte:119` 等) | `best`, `light`, `cd` → 6 键 `versions.policy_*` |
| `settings.replay_gain_${rgMode}_summary` / `_advice` (`account/settings/output/+page.svelte:124,247-248`) | `rgMode = (settings.replay_gain.mode ?? 'Off').toLowerCase()` ∈ `off`, `track`, `album`, `smart` → 已有 7 键：`*_summary` 4 条（off/track/album/smart）+ `*_advice` 3 条（track/album/smart；off 不取 advice）；另有 `settings.replay_gain_mode_{off,track,album}_desc` 3 键 |
| `profil.icon_${id}` | 11 个图标键：`casque`, `cassette`, `enceinte`, `etoile`, `lune`, `micro`, `note`, `onde`, `piano`, `radio`, `vinyle` |
| `podcasts.genre_${g.cle}` (`podcasts/+page.svelte:148`) | 11 流派键 + `all`：`all`, `arts`, `business`, `comedy`, `education`, `history`, `news`, `science`, `society`, `sports`, `technology`, `true_crime` |
| `podcasts.refresh_${v}` / `podcasts.cleanup_${v}` | refresh：`1h`, `6h`, `24h`, `never`；cleanup：`7d`, `30d`, `24h`, `never`, `now`（另各含 `_desc`） |
| `lyrics.format_${f}` | `lrc`, `lyricsfile`, `both` |
| `album_view.type_${k}` | `album`, `compilation`, `ep`, `single` |
| `audit.severity.${...}` / `audit.kind.${...}` | severity 5：`blocked`, `coherence`, `duplicate`, `essential`, `incomplete`；kind 12：`album_year_mismatch`, `duplicate`, `duplicate_track_number`, `missing_album`, `missing_artist`, `missing_cover`, `missing_title`, `missing_track_number`, `missing_year`, `not_writable`, `track_number_gap`, `undeclared_compilation` |
| `workshop.issue_${issue.key}` / `workshop.fix_${issue.action}` | issue：`album_artist`, `essential`, `featuring`, `genre`, `guessable`（+ plural `issue_one`/`issue_many`）；fix：`clean`, `fill_album_artist`, `from_path`, `online`, `tags` |
| `whats_new.slides.${s.id}.title` / `.text` | 15 个 slide id × 2：`artist_split`, `composers`, `folder_covers`, `lastfm`, `m4a_tags`, `mac_polish`, `native_ui`, `playback_start`, `podcast_listening`, `podcast_preview`, `podcasts`, `radios`, `servers`, `sidebar_organize`, `sources` |
| `album_split.${textKey}` | 46 键 `album_split.*`（含 `sure_*`、`unsure_*`、`hint_*`、`edited_*` 等动态小节） |
| `found_playlists.${key}_one` / `_n` | 7 组：`import`, `imported`, `imported_found`, `imported_missing`, `not_imported`, `some`, `title`（各 `_one` + `_n`） |
| `settings.${cle}` / `tracks_view.${palier}` / `tags.${c}` / `${kind}.{history_cleared,disabled,disabled_link,clear_history,clear_history_confirm}` | 需按调用点取值：`tracks_view` 的 `palier` 对应 `lossless`/`lossy`/`dsd`/`hires`/`standard` 等 27 键；`tags` 67 键（含 `tags.pic.*`）；`${kind}` 用于在线功能组 |

注：`guide.mode_${m.id}_${c}` 的 `con2` 只出现在 `exclusive`（`shared_con2` 不存在）；`settings.replay_gain_smart_summary`/`_advice` 是 `rgMode='smart'` 对应的扁平键（即模板实际命中项）— 具体可用键以第 4 节清单为准。

## 6. 后端按语言分支的用户可见字符串

### 6.1 确认：`backend/src/core/dlna_server/content_directory/browse.rs:158-182` `menu_title(menu, language)`

- 来源：`browse_library_root(..., &provider.language().await)`（`:67`）；`SqliteLibraryProvider::language()` 读 `settings` 表 `language`，缺省 `'fr'`（`backend/src/service/dlna/sqlite_provider.rs:68-72`）；trait 默认也返回 `'fr'`（`backend/src/core/dlna_server/library/provider.rs:149-151`，注释列 `(fr, en, es, de, it)`）。
- 3 个菜单 × 5 个显式语言 + 英文兜底 `_`：
  - `Menu::Artists`：`fr`="Artistes", `es`="Artistas", `de`="Künstler", `it`="Artisti", `ru`="Исполнители", `_`="Artists"（en 走兜底）
  - `Menu::Albums`：`es`="Álbumes", `de`="Alben", `it`="Album", `ru`="Альбомы", `_`="Albums"（fr/en 走兜底，法语与英文同形 `Albums`）
  - `Menu::Folders`：`fr`="Dossiers", `es`="Carpetas", `de`="Ordner", `it`="Cartelle", `ru`="Папки", `_`="Folders"（en 走兜底）
- 测试 `:515-518` 断言 `fr`/`en`/`de`/`ru` 的菜单标题。

### 6.2 其他 Rust 源码中的语言分支

- **唯一另一处语言分支字面量**：`backend/src/service/library/artist_portrait.rs:317-326` `music_hint(lang)`：`fr`="musique", `es`="música", `de`="Musik", `it`="musica", `ru`="музыка", `_`="music"。它被拼入 Wikipedia API 搜索词（`:327-331` `{query} {music_hint(lang)}`），用于消歧艺人肖像（如 "Muse"），**不是 UI 文案，但影响用户可见的肖像搜索结果**；`zh` 会走 `_` 默认 "music"（且维基语言码 `zh` 在 `artist_portrait.rs:257-261` 不会被回退到 en，会查询 `zh.wikipedia.org`）。
- 除上述两处外，全库 `backend/src/**/*.rs` 未发现按语言切换的用户可见字符串分支（已扫描 `match lang|language`、`if lang ==`、`"fr"`/`"en"`/`"ru"` 字面量与带重音字符的源码）。
- **非语言分支的相关事实（供 map 的 Not yet specified 参考，非本次问题的分支项）**：后端存在硬编码法语错误消息（如 `backend/src/service/dlna/sqlite_provider.rs:57` `"bibliothèque non partagée"`、控制器/服务中的法语错误码消息），按既定边界不重构，由前端 `errors.*` 117 条中文覆盖；`backend/src/service/mail/mail_service.rs` 未见按语言分支的邮件正文。

## 7. 事实与未确认项

- **已确认**：以上全部键数、差异、占位符、规则、动态取值与后端分支均来自工作树 `da7f699` 的直接源码/JSON 解析。
- **未确认 / 需实施期验证**：
  - `settings.replay_gain_${rgMode}_summary|_advice`、`versions.policy_${p}`、`${kind}.*` 等模板的全部运行时取值是否超出 en.json 中对应键集合（本清单以源码常量 + 已存在键为准）。
  - 21 条英文分歧的中文定稿由后续术语票决定；本文件仅记录桌面 zh.json 现有译文与两侧英文。
  - `zh` 下 `Intl.PluralRules('zh').select(n)` 与 `toLocaleString('zh')` 的界面效果未做浏览器抽查。

## 8. 机器可读附件

- `findings.json`：同一数据的结构化版本（21 条分歧、分组计数、375 + 724 完整键值、动态键集合、后端分支）。
- `analyze.py` / `generate.py`：只读解析与生成脚本。
