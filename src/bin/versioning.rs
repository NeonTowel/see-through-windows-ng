use std::{env, error::Error, fmt, fs, path::Path, str::FromStr};

use toml_edit::{Document, value};

fn main() -> Result<(), Box<dyn Error>> {
    match env::args().nth(1).as_deref() {
        Some("build") => increment_build_number(),
        Some("release") => bump_release_version(),
        Some(arg) => {
            Err(format!("Unsupported subcommand '{arg}'. Use 'build' or 'release'.").into())
        }
        None => Err("Missing subcommand: 'build' or 'release'".into()),
    }
}

fn increment_build_number() -> Result<(), Box<dyn Error>> {
    let current = read_build_number()?;
    let next = current.checked_add(1).ok_or("Build number overflowed")?;
    write_build_number(next)?;
    println!("Build number bumped to {next}");
    Ok(())
}

fn bump_release_version() -> Result<(), Box<dyn Error>> {
    let mut document = Document::from_str(&fs::read_to_string("Cargo.toml")?)?;
    let current_version = document["package"]["version"]
        .as_str()
        .ok_or("Missing package.version in Cargo.toml")?;
    let next_version = Version::parse(current_version)?.bump();
    document["package"]["version"] = value(next_version.to_string());
    fs::write("Cargo.toml", document.to_string())?;
    write_build_number(0)?;
    println!("Release version set to {next_version}");
    Ok(())
}

fn read_build_number() -> Result<u32, Box<dyn Error>> {
    const BUILD_NUMBER_FILE: &str = ".buildnumber";
    let path = Path::new(BUILD_NUMBER_FILE);
    if !path.exists() {
        write_build_number(0)?;
        return Ok(0);
    }

    let contents = fs::read_to_string(path)?;
    let value = contents.trim().parse::<u32>().unwrap_or(0);
    Ok(value)
}

fn write_build_number(value: u32) -> Result<(), Box<dyn Error>> {
    fs::write(".buildnumber", value.to_string())?;
    Ok(())
}

#[derive(Clone, Copy)]
struct Version {
    major: u8,
    minor: u8,
    patch: u8,
}

impl Version {
    fn parse(value: &str) -> Result<Self, Box<dyn Error>> {
        let components: Vec<_> = value.split('.').collect();
        if components.len() != 3 {
            return Err(format!("version '{value}' must be in MAJOR.MINOR.PATCH format").into());
        }

        let major = parse_component("major", components[0])?;
        let minor = parse_component("minor", components[1])?;
        let patch = parse_component("patch", components[2])?;

        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    fn bump(self) -> Self {
        if self.patch < 9 {
            Self {
                patch: self.patch + 1,
                ..self
            }
        } else if self.minor < 9 {
            Self {
                major: self.major,
                minor: self.minor + 1,
                patch: 0,
            }
        } else if self.major < 9 {
            Self {
                major: self.major + 1,
                minor: 0,
                patch: 0,
            }
        } else {
            Self {
                major: 0,
                minor: 0,
                patch: 0,
            }
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn parse_component(name: &str, input: &str) -> Result<u8, Box<dyn Error>> {
    input
        .parse::<u8>()
        .map_err(|err| format!("Failed to parse {name} version component: {err}").into())
}
