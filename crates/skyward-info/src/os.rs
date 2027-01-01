//! The name and version of the installed ROM, independent of the device's
//! hardware brand and the build identifier used by the OTA client.
//!
//! Property references: getActivity/DeviceCompat, oxygen-updater/build-props,
//! vivo Open Platform document 787 and LineageOS vendor/lineage/config/version.mk.

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Detected {
    pub name: &'static str,
    pub version: Option<String>,
}

/// Prefer the installed ROM's markers over firmware ancestry. A Redmi
/// running a ColorOS port can still carry all of HyperOS's version props
/// in system_ext. On OPlus ROMs, specific realme and OxygenOS markers take
/// precedence over the shared ColorOS properties.
pub(crate) fn detect(get: impl Fn(&str) -> Option<String>) -> Option<Detected> {
    let found = |name, version| Some(Detected { name, version });
    let first = |keys: &[&str]| keys.iter().find_map(|key| property(&get, key));

    // A port can opt into the iOS label with these metadata keys. Skyward
    // reads Android property files; it does not run on Apple devices.
    for key in ["ro.ios.version", "ro.build.version.ios"] {
        if let Some(raw) = property(&get, key) {
            let version = without_name(&raw, &["iOS"]);
            if numeric_version(version) {
                return found("iOS", Some(version.to_string()));
            }
        }
    }
    if property(&get, "ro.product.os.name").is_some_and(|name| name.eq_ignore_ascii_case("ios")) {
        let version = property(&get, "ro.product.os.version")
            .map(|raw| without_name(&raw, &["iOS"]).to_string())
            .filter(|version| numeric_version(version));
        return found("iOS", version);
    }
    if let Some(raw) = first(&["ro.lineage.display.version", "ro.lineage.version"]) {
        return found("LineageOS", Some(without_name(&raw, &["LineageOS"]).to_string()));
    }
    if let Some(raw) = first(&["ro.flyme.version.id", "ro.build.flyme.version", "ro.flyme.version"]) {
        return found("FlymeOS", Some(without_name(&raw, FLYME_NAMES).to_string()));
    }
    let display = property(&get, "ro.build.display.id");
    if let Some(version) = display.as_deref().and_then(|raw| after_name(raw, FLYME_NAMES)) {
        return found("FlymeOS", nonempty(version));
    }
    if let Some(raw) = property(&get, "ro.build.version.realmeui") {
        return found("realme UI", Some(raw.strip_prefix('V').unwrap_or(&raw).to_string()));
    }
    if let Some(raw) = property(&get, "ro.oxygen.version") {
        return found("OxygenOS", Some(without_name(&raw, OXYGEN_NAMES).to_string()));
    }
    if let Some(raw) = property(&get, "ro.rom.version") {
        if let Some(version) = after_name(&raw, OXYGEN_NAMES) {
            return found("OxygenOS", nonempty(version));
        }
        if let Some(version) = after_name(&raw, &["HydrogenOS", "Hydrogen OS", "H2OS"]) {
            return found("HydrogenOS", nonempty(version));
        }
    }
    if first(&["ro.build.version.oplusrom", "ro.build.version.opporom", "ro.build.version.oplusrom.display"]).is_some()
        || property(&get, "ro.oplus.version.my_manifest").is_some()
    {
        // Do not substitute the skin version (e.g. V17.0.0) for the build
        // label (e.g. PYB110_17.0.1.201(CN01)); coloros_version drops its model.
        let build_number = first(&[
            "ro.build.display.id.show",
            "persist.sys.oplus.ota_ver_display",
            "ro.build.display.id",
            "ro.build.display.ota",
            "ro.build.version.ota",
        ]);
        return found("ColorOS", build_number.map(|raw| coloros_version(&raw).to_string()));
    }
    if first(&["ro.flyme.published", "ro.meizu.setupwizard.flyme"]).is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1") {
        return found("FlymeOS", display);
    }
    if let Some(raw) = first(&["ro.mi.os.version.incremental", "ro.mi.os.version.name"]) {
        return found("HyperOS", Some(raw));
    }
    if property(&get, "ro.mi.os.version.code").is_some() {
        let version = property(&get, "ro.build.version.incremental").filter(|v| {
            v.strip_prefix("OS").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        });
        return found("HyperOS", version);
    }
    if let Some(raw) = property(&get, "ro.miui.ui.version.name") {
        return found("MIUI", Some(raw));
    }
    if property(&get, "ro.miui.ui.version.code").is_some() {
        return found("MIUI", property(&get, "ro.build.version.incremental"));
    }
    if let Some(raw) = first(&["ro.build.version.magic", "msc.config.magic.version", "ro.magic.systemversion"]) {
        return found("MagicOS", Some(without_name(&raw, &["MagicOS", "Magic OS", "System"]).to_string()));
    }
    if let Some(raw) = first(&["hw_sc.build.platform.version", "ro.build.version.harmony"]) {
        return found("HarmonyOS", Some(without_name(&raw, &["HarmonyOS"]).to_string()));
    }
    if let Some(raw) = property(&get, "ro.build.version.emui") {
        if let Some(version) = after_name(&raw, &["MagicUI", "Magic UI"]) {
            return found("Magic UI", nonempty(version));
        }
        return found("EMUI", Some(without_name(&raw, &["EmotionUI", "EMUI"]).to_string()));
    }
    // OriginOS also reports ro.vivo.os.name=Funtouch for compatibility.
    // The label shown in Settings carries the actual name and release.
    if let Some(raw) = property(&get, "ro.vivo.os.build.display.id") {
        if let Some(version) = after_name(&raw, &["OriginOS", "Origin OS"]) {
            return found("OriginOS", nonempty(version));
        }
        if let Some(version) = after_name(&raw, &["Funtouch OS", "FuntouchOS", "Funtouch"]) {
            return found("Funtouch OS", nonempty(version).or_else(|| property(&get, "ro.vivo.os.version")));
        }
    }
    if let Some(name) = property(&get, "ro.vivo.os.name") {
        if ["Funtouch", "Funtouch OS", "FuntouchOS"].iter().any(|n| name.eq_ignore_ascii_case(n)) {
            return found("Funtouch OS", property(&get, "ro.vivo.os.version"));
        }
        if name.eq_ignore_ascii_case("OriginOS") {
            return found("OriginOS", property(&get, "ro.vivo.os.version"));
        }
    }
    if let Some(version) = property(&get, "ro.build.version.oneui").and_then(|raw| one_ui_version(&raw)) {
        return found("One UI", Some(version));
    }
    for (name, key) in [
        ("Nothing OS", "ro.nothing.version.id"),
        ("Smartisan OS", "ro.smartisan.version"),
        ("nubia UI", "ro.build.nubia.rom.name"),
    ] {
        if let Some(raw) = property(&get, key) {
            return found(name, Some(without_name(&raw, &[name]).to_string()));
        }
    }
    None
}

const FLYME_NAMES: &[&str] = &["Flyme OS", "FlymeOS", "Flyme"];
const OXYGEN_NAMES: &[&str] = &["OxygenOS", "Oxygen OS", "O2OS"];

fn property(get: &impl Fn(&str) -> Option<String>, key: &str) -> Option<String> {
    let value = get(key)?;
    let value = value.trim();
    nonempty(value).filter(|v| !v.eq_ignore_ascii_case("unknown"))
}

fn nonempty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

fn after_name<'a>(value: &'a str, names: &[&str]) -> Option<&'a str> {
    for name in names {
        let Some((prefix, rest)) = value.split_at_checked(name.len()) else { continue };
        if prefix.eq_ignore_ascii_case(name) && !rest.starts_with(|c: char| c.is_alphabetic()) {
            return Some(rest.trim_start_matches([' ', '_', '-']).trim());
        }
    }
    None
}

fn without_name<'a>(value: &'a str, names: &[&str]) -> &'a str {
    after_name(value, names).filter(|rest| !rest.is_empty()).unwrap_or(value)
}

fn numeric_version(value: &str) -> bool {
    value.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

/// ColorOS build labels can repeat the model code, as in
/// `PMA110_PMA110_16.0.10.501(CN01)`. Keep the release and its region suffix.
fn coloros_version(raw: &str) -> &str {
    let mut version = raw;
    while let Some((model, rest)) = version.split_once('_')
        && model.bytes().any(|byte| byte.is_ascii_alphabetic())
        && model.bytes().any(|byte| byte.is_ascii_digit())
        && model.bytes().all(|byte| byte.is_ascii_alphanumeric())
    {
        version = rest;
    }
    if version.as_bytes().first().is_some_and(u8::is_ascii_digit) { version } else { raw }
}

fn one_ui_version(raw: &str) -> Option<String> {
    if raw.contains('.') {
        return numeric_version(raw).then(|| raw.to_string());
    }
    let code: u32 = raw.parse().ok()?;
    (code >= 10_000).then(|| format!("{}.{}.{}", code / 10_000, code / 100 % 100, code % 100))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn props(values: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let props: HashMap<String, String> = values.iter().map(|(key, value)| ((*key).into(), (*value).into())).collect();
        move |key| props.get(key).cloned()
    }

    #[test]
    fn vendor_os_detection_uses_the_system_specific_version() {
        let hyperos = detect(props(&[
            ("ro.mi.os.version.name", "OS3.0"),
            ("ro.mi.os.version.incremental", "OS3.0.307.0.WNKCNXM"),
            ("ro.miui.ui.version.name", "V14"),
        ]))
        .unwrap();
        assert_eq!(hyperos.name, "HyperOS");
        assert_eq!(hyperos.version.as_deref(), Some("OS3.0.307.0.WNKCNXM"));

        let coloros = detect(props(&[
            ("ro.mi.os.version.incremental", "OS4.0.2.0.XNKCNXM"),
            ("ro.miui.ui.version.name", "V816"),
            ("ro.build.version.oplusrom", "V17.0.0"),
            ("ro.build.display.id.show", "PYB110_17.0.1.201(CN01)"),
        ]))
        .unwrap();
        assert_eq!(coloros.name, "ColorOS");
        assert_eq!(coloros.version.as_deref(), Some("17.0.1.201(CN01)"));

        let flyme = detect(props(&[("ro.build.display.id", "Flyme OS 10.5.0.0A")])).unwrap();
        assert_eq!(flyme.name, "FlymeOS");
        assert_eq!(flyme.version.as_deref(), Some("10.5.0.0A"));

        let vivo = detect(props(&[
            ("ro.vivo.os.build.display.id", "OriginOS 7"),
            ("ro.vivo.os.name", "Funtouch"),
            ("ro.vivo.os.version", "17.0"),
        ]))
        .unwrap();
        assert_eq!(vivo, Detected { name: "OriginOS", version: Some("7".into()) });
    }

    #[test]
    fn coloros_does_not_display_the_skin_version_as_the_build_number() {
        let coloros = detect(props(&[("ro.build.version.oplusrom", "V17.0.0")]));
        assert_eq!(coloros, Some(Detected { name: "ColorOS", version: None }));
        assert_eq!(detect(props(&[("ro.build.display.id", "AP3A.240905.015")])), None);
    }

    #[test]
    fn coloros_keeps_a_version_that_has_no_model_prefix() {
        let coloros = detect(props(&[
            ("ro.build.version.oplusrom", "V17.0.0"),
            ("ro.build.display.id.show", "17.0.1.201(CN01)"),
        ]))
        .unwrap();
        assert_eq!(coloros.version.as_deref(), Some("17.0.1.201(CN01)"));
        assert_eq!(coloros_version("PMA110_PMA110_16.0.10.501(CN01)"), "16.0.10.501(CN01)");
        assert_eq!(coloros_version("PMA110_unknown"), "PMA110_unknown");
    }

    #[test]
    fn other_common_vendor_os_versions_are_detected() {
        let one_ui = detect(props(&[("ro.build.version.oneui", "60100")])).unwrap();
        assert_eq!(one_ui, Detected { name: "One UI", version: Some("6.1.0".into()) });

        let magic = detect(props(&[("ro.build.version.magic", "MagicOS_9.0.0")])).unwrap();
        assert_eq!(magic.name, "MagicOS");
        assert_eq!(magic.version.as_deref(), Some("9.0.0"));

        let ios = detect(props(&[("ro.build.version.ios", "18.6")])).unwrap();
        assert_eq!(ios, Detected { name: "iOS", version: Some("18.6".into()) });

        let harmony = detect(props(&[("hw_sc.build.platform.version", "6.0.0")])).unwrap();
        assert_eq!(harmony, Detected { name: "HarmonyOS", version: Some("6.0.0".into()) });

        let realme = detect(props(&[
            ("ro.build.version.realmeui", "V7.0.0"),
            ("ro.build.version.oplusrom", "V17.0.0"),
        ]))
        .unwrap();
        assert_eq!(realme, Detected { name: "realme UI", version: Some("7.0.0".into()) });

        let oxygen = detect(props(&[
            ("ro.oxygen.version", "16.0"),
            ("ro.build.version.oplusrom", "V16.0.0"),
        ]))
        .unwrap();
        assert_eq!(oxygen, Detected { name: "OxygenOS", version: Some("16.0".into()) });
    }
}
