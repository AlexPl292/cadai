//! Product skills for agents that use cadai (Agent Skills format). The source is the
//! repository's `skills/<name>/` directories; `build.rs` embeds every file, so the CLI and the
//! MCP server serve the same bytes.

/// Every skill file: (path relative to `skills/`, content), sorted by path.
pub const FILES: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/skills.rs"));

/// One skill: its name (directory) and the `description` of its frontmatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: &'static str,
    pub description: &'static str,
}

/// All skills, sorted by name.
pub fn list() -> Vec<Skill> {
    FILES
        .iter()
        .filter_map(|(path, text)| {
            let name = path.strip_suffix("/SKILL.md")?;
            (!name.contains('/')).then(|| Skill {
                name,
                description: field(text, "description").unwrap_or(""),
            })
        })
        .collect()
}

/// Value of the flat frontmatter field `key` of a SKILL.md.
fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    rest[..end]
        .lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(": "))
}

/// File `file` (relative to the skill directory) of skill `name`.
pub fn file(name: &str, file: &str) -> Result<&'static str, String> {
    let skills = list();
    if !skills.iter().any(|s| s.name == name) {
        let names: Vec<String> = skills.iter().map(|s| format!("`{}`", s.name)).collect();
        return Err(format!(
            "unknown skill `{name}`. Hint: skills: {}.",
            names.join(", ")
        ));
    }
    let prefix = format!("{name}/");
    let mut files = Vec::new();
    for (path, text) in FILES {
        if let Some(rel) = path.strip_prefix(&prefix) {
            if rel == file {
                return Ok(text);
            }
            files.push(format!("`{rel}`"));
        }
    }
    Err(format!(
        "skill `{name}` has no file `{file}`. Hint: its files: {}.",
        files.join(", ")
    ))
}

/// The flat `key: value` frontmatter of skill `name`'s SKILL.md, in file order.
pub fn frontmatter(name: &str) -> Vec<(&'static str, &'static str)> {
    let Ok(text) = file(name, "SKILL.md") else {
        return Vec::new();
    };
    let Some(rest) = text.strip_prefix("---\n") else {
        return Vec::new();
    };
    let end = rest.find("\n---\n").unwrap_or(0);
    rest[..end]
        .lines()
        .filter_map(|l| l.split_once(": "))
        .collect()
}

/// Every file of skill `name`: (path relative to the skill directory, content), sorted.
pub fn files(name: &str) -> Vec<(&'static str, &'static str)> {
    let prefix = format!("{name}/");
    FILES
        .iter()
        .filter_map(|(path, text)| Some((path.strip_prefix(&prefix)?, *text)))
        .collect()
}

/// One line per skill: `<name>: <description>`.
pub fn listing() -> String {
    list()
        .iter()
        .map(|s| format!("{}: {}\n", s.name, s.description))
        .collect()
}
