//! File association descriptors for `.amproj` and `.amxml` project files across desktop OSes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileAssociation {
    pub extension: &'static str,
    pub mime_type: &'static str,
    pub description: &'static str,
    pub prog_id: &'static str,
}

pub const PROJECT_ASSOCIATIONS: &[FileAssociation] = &[
    FileAssociation {
        extension: "amproj",
        mime_type: "application/x-absentmotion-project",
        description: "AbsentMotion Project Bundle",
        prog_id: "AbsentMotion.Project.1",
    },
    FileAssociation {
        extension: "amxml",
        mime_type: "application/x-absentmotion+xml",
        description: "AbsentMotion Scene XML",
        prog_id: "AbsentMotion.SceneXml.1",
    },
];

pub fn lookup_association(path: &str) -> Option<&'static FileAssociation> {
    let ext = path.rsplit_once('.')?.1.trim().to_ascii_lowercase();
    PROJECT_ASSOCIATIONS.iter().find(|a| a.extension == ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_project_extensions() {
        assert_eq!(
            lookup_association("demo.AMPROJ").map(|a| a.extension),
            Some("amproj")
        );
        assert!(lookup_association("video.mp4").is_none());
    }
}
