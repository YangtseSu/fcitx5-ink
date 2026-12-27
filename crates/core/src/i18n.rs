// SPDX-FileCopyrightText: 2026 Yangtse Su <yangtsesu@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Interface text. The Simplified Chinese source string is the lookup key and
//! the fallback; [`ZH_HANT`] holds the Traditional Chinese (Taiwan) wording
//! used when the message locale asks for it. This only affects displayed text,
//! never the recognition language.

use std::env;
use std::fmt::Display;
use std::sync::OnceLock;

/// Simplified Chinese source, Traditional Chinese (Taiwan) translation. Each
/// `{}` is filled in order by [`tr_format`].
const ZH_HANT: &[(&str, &str)] = &[
    // Main window
    ("墨笔手写", "墨筆手寫"),
    ("设置", "設定"),
    ("快捷键、语言和笔画设置", "快捷鍵、語言與筆畫設定"),
    ("复制首选", "複製首選字"),
    ("复制第一个候选到剪贴板", "複製第一個候選字到剪貼簿"),
    ("请在这里书写", "請在這裡書寫"),
    ("撤销", "復原"),
    ("重做", "重做"),
    ("删末笔", "刪除末筆"),
    ("清空", "清除"),
    ("撤销上一笔（Ctrl+Z）", "復原上一筆（Ctrl+Z）"),
    (
        "重做（Ctrl+Shift+Z 或 Ctrl+Y）",
        "重做（Ctrl+Shift+Z 或 Ctrl+Y）",
    ),
    (
        "删除最后一笔且不能重做（BackSpace）",
        "刪除最後一筆，無法重做（BackSpace）",
    ),
    ("清空全部笔迹（Delete）", "清除全部筆跡（Delete）"),
    ("识别结果", "辨識結果"),
    (
        "点击候选输入，或按数字键快速选择",
        "點選候選字即可輸入，或按數字鍵快速選擇",
    ),
    (
        "写下一个字，候选会出现在这里",
        "寫下一個字，候選字會顯示在這裡",
    ),
    (
        "每写完一笔，自动更新识别结果",
        "每寫完一筆，就會自動更新辨識結果",
    ),
    ("输入 {}（数字 {}）", "輸入 {}（數字鍵 {}）"),
    ("输入 {}", "輸入 {}"),
    // Status line
    ("在左侧书写，松开后自动识别", "在左側書寫，放開後自動辨識"),
    ("书写中，松开后自动识别", "書寫中，放開後自動辨識"),
    ("识别中…", "辨識中…"),
    ("已识别 {} 个候选", "已辨識出 {} 個候選字"),
    ("未识别到内容，重写一次", "沒有辨識到內容，請重寫一次"),
    ("识别失败：{}", "辨識失敗：{}"),
    ("识别线程已退出", "辨識執行緒已結束"),
    ("未找到 {}", "找不到 {}"),
    ("还没有候选", "還沒有候選字"),
    ("已复制到剪贴板", "已複製到剪貼簿"),
    ("输入中…", "輸入中…"),
    ("已输入，继续写下一个字", "已輸入，請繼續寫下一個字"),
    (
        "输入失败（{}），已复制到剪贴板",
        "輸入失敗（{}），已複製到剪貼簿",
    ),
    (
        "输入线程已退出，已复制到剪贴板",
        "輸入執行緒已結束，已複製到剪貼簿",
    ),
    // Settings window
    ("墨笔设置", "墨筆設定"),
    ("取消", "取消"),
    ("保存", "儲存"),
    ("快捷键", "快捷鍵"),
    (
        "fcitx5 键名，例如 Control+Alt+H 或 Super+i；至少包含一个修饰键。",
        "fcitx5 按鍵名稱，例如 Control+Alt+H 或 Super+i；至少須包含一個修飾鍵。",
    ),
    (
        "环境变量 FCITX5_INK_HOTKEY 覆盖了快捷键设置。",
        "快捷鍵設定已被環境變數 FCITX5_INK_HOTKEY 覆寫。",
    ),
    ("手写语言", "手寫語言"),
    ("笔画粗细", "筆畫粗細"),
    ("候选数量", "候選字數量"),
    (
        "无法确定配置目录（XDG_CONFIG_HOME 或 HOME）",
        "無法確定設定檔目錄（XDG_CONFIG_HOME 或 HOME）",
    ),
    ("保存中…", "儲存中…"),
    ("设置已保存", "設定已儲存"),
    ("保存线程已退出", "儲存執行緒已結束"),
    ("fcitx5 不接受这个快捷键", "fcitx5 不接受這個快捷鍵"),
    ("保存失败：{}", "儲存失敗：{}"),
    (
        "已保存，但重新加载失败（{}）；重启 fcitx5 后生效",
        "已儲存，但重新載入失敗（{}）；重新啟動 fcitx5 後生效",
    ),
    (
        "已保存；fcitx5 未运行，重启后生效",
        "已儲存；fcitx5 目前未執行，啟動後生效",
    ),
    // Config validation and file errors
    (
        "笔画粗细必须在 {} 到 {} 之间",
        "筆畫粗細必須介於 {} 到 {} 之間",
    ),
    (
        "候选数量必须在 {} 到 {} 之间",
        "候選字數量必須介於 {} 到 {} 之間",
    ),
    ("配置文件无效：{}", "設定檔無效：{}"),
    ("读取 {} 失败：{}", "讀取 {} 失敗：{}"),
    ("生成配置失败：{}", "產生設定檔失敗：{}"),
    ("{} 没有父目录", "{} 沒有上層目錄"),
    ("{} 没有文件名", "{} 沒有檔案名稱"),
    ("创建 {} 失败：{}", "建立 {} 失敗：{}"),
    ("写入 {} 失败：{}", "寫入 {} 失敗：{}"),
    ("同步 {} 失败：{}", "同步 {} 失敗：{}"),
    ("重命名 {} 失败：{}", "重新命名 {} 失敗：{}"),
    ("快捷键不能为空", "快捷鍵不能留空"),
    ("快捷键包含空项", "快捷鍵包含空白項目"),
    (
        "快捷键必须包含 Shift、Control、Alt、Super 或 Hyper",
        "快捷鍵必須包含 Shift、Control、Alt、Super 或 Hyper",
    ),
    ("不认识的修饰键：{}", "無法辨識的修飾鍵：{}"),
    ("重复的修饰键：{}", "重複的修飾鍵：{}"),
    ("快捷键缺少主键", "快捷鍵缺少主要按鍵"),
    ("无效的按键名：{}", "無效的按鍵名稱：{}"),
];

/// Translate a fixed interface string for the current message locale.
pub fn tr(source: &'static str) -> &'static str {
    static TRADITIONAL: OnceLock<bool> = OnceLock::new();
    let traditional = *TRADITIONAL.get_or_init(|| {
        let [language, lc_all, lc_messages, lang] =
            ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|key| env::var(key).ok());
        wants_traditional(
            language.as_deref(),
            lc_all.as_deref(),
            lc_messages.as_deref(),
            lang.as_deref(),
        )
    });
    translate(source, traditional)
}

/// Translate a string and replace each `{}` with the next argument.
pub fn tr_format(source: &'static str, arguments: &[&dyn Display]) -> String {
    fill(tr(source), arguments)
}

fn translate(source: &'static str, traditional: bool) -> &'static str {
    if !traditional {
        return source;
    }
    ZH_HANT
        .iter()
        .find(|(key, _)| *key == source)
        .map_or(source, |(_, translation)| translation)
}

fn fill(template: &str, arguments: &[&dyn Display]) -> String {
    debug_assert_eq!(template.matches("{}").count(), arguments.len());
    let mut parts = template.split("{}");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for (argument, part) in arguments.iter().zip(parts) {
        text.push_str(&argument.to_string());
        text.push_str(part);
    }
    text
}

/// Pure locale selection with gettext's precedence: the first non-empty value
/// of `LC_ALL`, `LC_MESSAGES` and `LANG` is the locale, and the `LANGUAGE`
/// list replaces it unless that locale is unset or `C`/`POSIX`. The first
/// Chinese entry decides; anything else keeps the source text.
fn wants_traditional(
    language: Option<&str>,
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    lang: Option<&str>,
) -> bool {
    let Some(locale) = [lc_all, lc_messages, lang]
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
    else {
        return false;
    };
    if matches!(locale.split('.').next(), Some("C" | "POSIX")) {
        return false;
    }
    language
        .filter(|value| !value.is_empty())
        .unwrap_or(locale)
        .split(':')
        .find_map(chinese_script)
        .unwrap_or(false)
}

/// `Some(true)` for a Traditional Chinese locale name, `Some(false)` for any
/// other Chinese one and `None` for other languages. An explicit script wins
/// over the region, so `zh_Hans_HK` is Simplified.
fn chinese_script(locale: &str) -> Option<bool> {
    let name = locale.split(['.', '@']).next()?.to_ascii_lowercase();
    let mut subtags = name.split(['_', '-']);
    if subtags.next() != Some("zh") {
        return None;
    }
    Some(matches!(subtags.next(), Some("hant" | "tw" | "hk" | "mo")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn from_lang(lang: &str) -> bool {
        wants_traditional(None, None, None, Some(lang))
    }

    #[test]
    fn traditional_locales_are_recognized() {
        for lang in [
            "zh_TW",
            "zh_TW.UTF-8",
            "zh_HK.UTF-8",
            "zh_MO",
            "zh_TW.UTF-8@radical",
            "zh_Hant",
            "zh_Hant_TW.UTF-8",
            "zh-Hant-HK",
            "zh-tw",
        ] {
            assert!(from_lang(lang), "{lang}");
        }
    }

    #[test]
    fn other_locales_keep_the_source_text() {
        for lang in [
            "",
            "C",
            "C.UTF-8",
            "POSIX",
            "en_US.UTF-8",
            "ja_JP.UTF-8",
            "zh",
            "zh_CN.UTF-8",
            "zh_SG",
            "zh_Hans",
            "zh_Hans_HK",
        ] {
            assert!(!from_lang(lang), "{lang}");
        }
        assert!(!wants_traditional(None, None, None, None));
        assert_eq!(translate("设置", false), "设置");
        assert_eq!(translate("设置", true), "設定");
        assert_eq!(translate("unlisted", true), "unlisted");
    }

    #[test]
    fn locale_variables_follow_gettext_precedence() {
        let (tw, cn, en) = (Some("zh_TW.UTF-8"), Some("zh_CN.UTF-8"), Some("en_US"));
        assert!(wants_traditional(None, tw, cn, cn));
        assert!(!wants_traditional(None, cn, tw, tw));
        assert!(wants_traditional(None, None, tw, cn));
        assert!(wants_traditional(None, Some(""), Some(""), tw));

        assert!(wants_traditional(Some("zh_TW"), cn, None, None));
        assert!(!wants_traditional(Some("zh_CN:zh_TW"), None, None, tw));
        assert!(wants_traditional(Some("en:zh_TW:zh_CN"), None, None, en));
        assert!(!wants_traditional(Some("en"), None, None, tw));
        assert!(wants_traditional(Some(""), None, None, tw));
        assert!(!wants_traditional(Some("zh_TW"), Some("C"), None, tw));
        assert!(!wants_traditional(Some("zh_TW"), None, None, None));
    }

    #[test]
    fn arguments_fill_placeholders_in_order() {
        assert_eq!(
            fill("输入 {}（数字 {}）", &[&"{}", &1]),
            "输入 {}（数字 1）"
        );
        assert_eq!(fill("{} 没有父目录", &[&"/"]), "/ 没有父目录");
    }

    #[test]
    fn every_translation_is_complete() {
        let mut seen = HashSet::new();
        for (source, translation) in ZH_HANT {
            assert!(seen.insert(source), "duplicate: {source}");
            assert!(!translation.trim().is_empty(), "empty: {source}");
            assert_eq!(
                source.matches("{}").count(),
                translation.matches("{}").count(),
                "placeholders differ: {source}"
            );
        }
    }

    /// Every Chinese literal in the non-test code that shows text needs an
    /// entry in the table, and every entry must still be in use.
    #[test]
    fn the_table_matches_the_strings_in_use() {
        let mut used = HashSet::new();
        for file in [
            include_str!("config.rs"),
            include_str!("../../panel/src/main.rs"),
        ] {
            let code = file.split("#[cfg(test)]").next().unwrap();
            used.extend(
                code.split('"')
                    .skip(1)
                    .step_by(2)
                    .filter(|text| text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))),
            );
        }
        let listed: HashSet<&str> = ZH_HANT.iter().map(|(source, _)| *source).collect();
        let missing: Vec<_> = used.difference(&listed).collect();
        let unused: Vec<_> = listed.difference(&used).collect();
        assert!(missing.is_empty(), "add to ZH_HANT: {missing:?}");
        assert!(unused.is_empty(), "remove from ZH_HANT: {unused:?}");
    }
}
