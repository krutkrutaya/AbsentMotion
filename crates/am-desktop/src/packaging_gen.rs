//! Desktop packaging manifest generators: Linux `.desktop`, Debian `control`, and RPM spec.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageMeta {
    pub app_name: String,
    pub package_id: String,
    pub version: String,
    pub arch: String,
    pub flavor: String,
    pub exec_name: String,
    pub maintainer: String,
    pub summary: String,
}

impl PackageMeta {
    pub fn default_desktop(version: &str, arch: &str, flavor: &str) -> Self {
        Self {
            app_name: "AbsentMotion".into(),
            package_id: format!("absentmotion-{flavor}"),
            version: version.into(),
            arch: arch.into(),
            flavor: flavor.into(),
            exec_name: "am-app".into(),
            maintainer: "AbsentMotion Maintainers <dev@absentmotion.app>".into(),
            summary: "Cross-platform motion graphics and vector animation editor".into(),
        }
    }

    pub fn render_dot_desktop(&self) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={} %F\nIcon=absentmotion\nTerminal=false\nCategories=AudioVideo;Graphics;Video;\nMimeType=application/x-absentmotion+xml;\n",
            self.app_name, self.summary, self.exec_name
        )
    }

    pub fn render_deb_control(&self) -> String {
        format!(
            "Package: {}\nVersion: {}\nSection: video\nPriority: optional\nArchitecture: {}\nMaintainer: {}\nDescription: {}\n Built with Rust ({} flavor).\n",
            self.package_id, self.version, self.arch, self.maintainer, self.summary, self.flavor
        )
    }

    pub fn render_rpm_spec_header(&self) -> String {
        format!(
            "Name: {}\nVersion: {}\nRelease: 1%{{?dist}}\nSummary: {}\nLicense: GPL-3.0-or-later\nBuildArch: {}\n",
            self.package_id, self.version, self.summary, self.arch
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_desktop_and_deb_manifests() {
        let meta = PackageMeta::default_desktop("6.1.1", "amd64", "foss");
        assert!(meta.render_dot_desktop().contains("[Desktop Entry]"));
        assert!(meta
            .render_deb_control()
            .contains("Package: absentmotion-foss"));
        assert!(meta.render_rpm_spec_header().contains("Version: 6.1.1"));
    }
}
