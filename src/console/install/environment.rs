//! The `.env` file of an installation, and the variables set outside it.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use laravel::config::Env;
use laravel::crypt::Encrypter;

type Restart = Box<dyn Fn() -> io::Result<u8> + Send + Sync>;

/// Where `eracms:install` installs: the directory holding `.env`, and the variables the server set.
///
/// `main` registers it, so an application of a test cannot write the developer's `.env` by accident.
pub struct Installation {
    directory: PathBuf,
    server: HashMap<String, String>,
    restart: Restart,
}

impl Installation {
    /// The working directory. Call it before the application runs, which exports `.env` to the process.
    pub fn current() -> Self {
        let server: HashMap<_, _> = std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        let inherited: Vec<_> = std::env::vars_os().collect();
        Self::new(".", server, move || {
            // Without what `.env` exported here, the new process reads the file as it is now...
            let status = Command::new(std::env::current_exe()?)
                .args(std::env::args_os().skip(1))
                .env_clear()
                .envs(inherited.clone())
                .status()?;
            Ok(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1))
        })
    }

    pub fn new(
        directory: impl Into<PathBuf>,
        server: HashMap<String, String>,
        restart: impl Fn() -> io::Result<u8> + Send + Sync + 'static,
    ) -> Self {
        Self {
            directory: directory.into(),
            server,
            restart: Box::new(restart),
        }
    }

    pub(super) fn directory(&self) -> &Path {
        &self.directory
    }

    /// Runs the command again in a new process, which reads the configuration anew.
    pub(super) fn restart(&self) -> laravel::Result<u8> {
        (self.restart)()
            .map_err(|error| laravel::Error::msg(format!("Cannot continue the installation in a new process: {error}")))
    }

    fn file(&self) -> PathBuf {
        self.directory.join(".env")
    }

    pub(super) fn has_environment_file(&self) -> bool {
        self.file().exists()
    }

    fn contents(&self) -> laravel::Result<String> {
        match fs::read_to_string(self.file()) {
            Ok(contents) => Ok(contents),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            Err(error) => Err(laravel::Error::msg(format!("`.env` cannot be read: {error}"))),
        }
    }

    /// The variables the application will read at its next start: the server's win over `.env`.
    pub(super) fn variables(&self) -> laravel::Result<HashMap<String, String>> {
        let mut variables: HashMap<_, _> = parse(&self.contents()?)?.into_iter().rev().collect();
        variables.extend(self.server.clone());
        Ok(variables)
    }

    pub(super) fn env(&self) -> laravel::Result<Env> {
        Ok(Env::from_iter(self.variables()?))
    }

    /// Whether `APP_ENV` is declared as production, by the server or by `.env`.
    pub(super) fn declares_production(&self) -> laravel::Result<bool> {
        let declared = [
            self.server.get("APP_ENV").cloned(),
            value_of(&self.contents()?, "APP_ENV")?,
        ];
        Ok(declared.iter().flatten().any(|value| is_production(value)))
    }

    pub(super) fn is_set_by_process(&self, key: &str) -> bool {
        self.server.contains_key(key)
    }

    /// The names of the server variables that would make the application ignore these answers.
    pub(super) fn overriding(&self, answers: &[(&'static str, String)]) -> Vec<&'static str> {
        answers
            .iter()
            .filter(|(key, answer)| self.server.get(*key).is_some_and(|value| value != answer))
            .map(|(key, _)| *key)
            .collect()
    }

    /// Creates the missing `.env` from `.env.example`, with a new `APP_KEY`.
    pub(super) fn create_environment_file(&self) -> laravel::Result<()> {
        let template = fs::read_to_string(self.directory.join(".env.example")).map_err(|error| {
            laravel::Error::msg(format!(
                "`.env` is missing and `.env.example` cannot be read to create it: {error}"
            ))
        })?;
        let environment = value_of(&template, "APP_ENV")?.unwrap_or_default();
        if environment.trim().is_empty() || is_production(&environment) {
            return Err(laravel::Error::msg(
                "`.env.example` must set a non-production `APP_ENV`, so `.env` was not created.",
            ));
        }
        let contents = with_values(&template, &[("APP_KEY", new_key())])?;

        let not_written = |error| laravel::Error::msg(format!("`.env` could not be written: {error}"));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(self.file()).map_err(not_written)?;
        file.write_all(contents.as_bytes()).map_err(|error| {
            // A partial file would be taken for the operator's own at the next run...
            let _ = fs::remove_file(self.file());
            not_written(error)
        })
    }

    /// Gives a blank `APP_KEY` a value, and says whether it did.
    pub(super) fn fill_application_key(&self) -> laravel::Result<bool> {
        if value_of(&self.contents()?, "APP_KEY")?.is_some_and(|key| !key.is_empty()) {
            return Ok(false);
        }
        self.write(&[("APP_KEY", new_key())])?;
        Ok(true)
    }

    /// Changes only the lines of these variables, adding the absent ones.
    pub(super) fn write(&self, values: &[(&str, String)]) -> laravel::Result<()> {
        let contents = with_values(&self.contents()?, values)?;
        let not_written = |error| laravel::Error::msg(format!("`.env` could not be written: {error}"));
        let mut temporary = tempfile::NamedTempFile::new_in(&self.directory).map_err(not_written)?;
        temporary.write_all(contents.as_bytes()).map_err(not_written)?;
        temporary
            .persist(self.file())
            .map_err(|error| not_written(error.error))?;
        Ok(())
    }
}

fn new_key() -> String {
    Encrypter::generate_key(laravel::config().app.cipher)
}

fn is_production(environment: &str) -> bool {
    laravel::config::app::App::from_env(&Env::from_iter([("APP_ENV", environment)]))
        .env
        .is_production()
}

/// Parses as the framework does. A mistake is reported without the line, which may hold a secret.
fn parse(contents: &str) -> laravel::Result<Vec<(String, String)>> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    dotenvy::from_read_iter(contents.as_bytes())
        .collect::<Result<_, _>>()
        .map_err(|_| laravel::Error::msg("`.env` is not a valid environment file."))
}

/// The first assignment wins, as when the application reads the file.
fn value_in<'a>(variables: &'a [(String, String)], key: &str) -> Option<&'a str> {
    variables
        .iter()
        .find_map(|(name, value)| (name == key).then_some(value.as_str()))
}

fn assignment(line: &str, key: &str) -> Option<String> {
    let mut variables = parse(line).ok()?;
    let (name, value) = variables.pop()?;
    (variables.is_empty() && name == key).then_some(value)
}

fn inline_comment<'a>(line: &'a str, key: &str, value: &str) -> Option<&'a str> {
    // Let dotenvy distinguish a comment from a hash inside a value.
    line.match_indices('#').find_map(|(index, _)| {
        let prefix = &line[..index];
        let trimmed = prefix.trim_end_matches([' ', '\t']);
        if trimmed.len() == prefix.len() && !trimmed.ends_with('=') {
            return None;
        }
        (assignment(trimmed, key).as_deref() == Some(value)).then_some(&line[trimmed.len()..])
    })
}

fn value_of(contents: &str, key: &str) -> laravel::Result<Option<String>> {
    Ok(value_in(&parse(contents)?, key).map(str::to_owned))
}

fn encode_value(value: &str) -> String {
    if !value
        .chars()
        .any(|character| character.is_whitespace() || matches!(character, '"' | '\'' | '\\' | '$' | '#'))
    {
        return value.to_owned();
    }

    let escaped = value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}

fn unsafe_environment_edit() -> laravel::Error {
    laravel::Error::msg(".env could not be changed safely: write each variable on one line of its own.")
}

fn with_values(contents: &str, values: &[(&str, String)]) -> laravel::Result<String> {
    let (bom, contents) = contents
        .strip_prefix('\u{feff}')
        .map_or(("", contents), |body| ("\u{feff}", body));
    let before = parse(contents)?;
    let mut lines: Vec<String> = contents.split('\n').map(str::to_owned).collect();
    let mut first = String::new();
    let mut absent = Vec::new();
    for (key, value) in values {
        if value_in(&before, key) == Some(value) {
            continue;
        }
        let encoded = encode_value(value);
        let offsets = std::iter::once(0).chain(contents.match_indices('\n').map(|(index, _)| index + 1));
        let mut replaced = 0;
        for (line, offset) in lines.iter_mut().zip(offsets) {
            if let Some(previous) = assignment(line, key) {
                // A line inside a quoted multiline value may look like an assignment on its own.
                if parse(&contents[..offset]).is_err() {
                    return Err(unsafe_environment_edit());
                }
                let (body, end) = line.strip_suffix('\r').map_or((line.as_str(), ""), |body| (body, "\r"));
                let comment = inline_comment(body, key, &previous).unwrap_or_default();
                let separator = if comment.starts_with('#') { " " } else { "" };
                *line = format!("{key}={encoded}{separator}{comment}{end}");
                replaced += 1;
            }
        }
        if replaced != before.iter().filter(|(name, _)| name == key).count() {
            return Err(unsafe_environment_edit());
        }
        if replaced == 0 {
            let line = format!("{key}={encoded}\n");
            if *key == "APP_NAME" && value_in(&before, "MAIL_FROM_NAME").is_some() {
                // Dotenv expands references using assignments it has already read.
                first.push_str(&line);
            } else {
                absent.push(line);
            }
        }
    }
    let mut changed = format!("{bom}{first}{}", lines.join("\n"));
    if !absent.is_empty() {
        if !changed.is_empty() && !changed.ends_with('\n') {
            changed.push('\n');
        }
        changed.push_str(&absent.concat());
    }

    let after = parse(&changed)?;
    if !values.iter().all(|(key, value)| value_in(&after, key) == Some(value)) {
        return Err(unsafe_environment_edit());
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_of_the_given_variables_change() {
        let contents = "# kept\r\nA=1\r\nB=\"two words\" # kept\r\n\r\nC=3\r\n";

        let changed = with_values(contents, &[("A", "9".into()), ("D", "4".into())]).unwrap();

        assert_eq!(changed, "# kept\r\nA=9\r\nB=\"two words\" # kept\r\n\r\nC=3\r\nD=4\n");
    }

    #[test]
    fn a_change_that_would_cut_a_multiline_value_is_refused() {
        assert!(with_values("A=\"one\ntwo\"\n", &[("A", "9".into())]).is_err());
    }

    #[test]
    fn an_absent_name_is_written_before_the_mail_reference() {
        let contents = "\u{feff}# Kept\nMAIL_FROM_NAME=\"${APP_NAME}\"\n";
        let name = "Caffè \"Roma\" \\ $5 #1";
        let changed = with_values(contents, &[("APP_NAME", name.into())]).unwrap();

        assert!(changed.starts_with("\u{feff}APP_NAME="));
        assert!(changed.ends_with(&contents['\u{feff}'.len_utf8()..]));
        assert_eq!(value_of(&changed, "APP_NAME").unwrap().as_deref(), Some(name));
    }

    #[test]
    fn an_assignment_inside_another_value_is_never_rewritten() {
        let contents = "OTHER=\"one\nAPP_NAME=inside\ntwo\"\nAPP_NAME=Old\n";
        assert!(with_values(contents, &[("APP_NAME", "New".into())]).is_err());
    }

    #[test]
    fn comments_are_preserved_after_quoted_and_blank_values() {
        let contents = "A=\"one # literal\"  # kept\r\nB=# also kept\nC=one#literal\nD='four' # kept\n";
        let changed = with_values(
            contents,
            &[
                ("A", "1".into()),
                ("B", "2".into()),
                ("C", "3".into()),
                ("D", "4".into()),
            ],
        )
        .unwrap();
        assert_eq!(changed, "A=1  # kept\r\nB=2 # also kept\nC=3\nD=4 # kept\n");
    }
}
