// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The server: its tools, and what it answers.

use std::io::{self, BufRead, Write};

use json::schema::Schema;
use json::{Object, Value};

use crate::rpc::{self, object, refusal, reply, string, Line, Message};
use crate::rpc::{INVALID_PARAMS, INVALID_REQUEST, UNKNOWN_METHOD};

/// The versions of the protocol that are spoken, the newest first.
pub const VERSIONS: [&str; 2] = ["2025-11-25", "2025-06-18"];

/// The longest line that is read, unless `Server::longest_line` says another.
const LONGEST_LINE: usize = 4 << 20;

/// What a tool says to the model.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Text(String),
    /// An object, for a program to read. The model gets it as a text of JSON too.
    Object(Object),
}

impl From<String> for Answer {
    fn from(text: String) -> Answer {
        Answer::Text(text)
    }
}

impl From<&str> for Answer {
    fn from(text: &str) -> Answer {
        Answer::Text(text.to_string())
    }
}

/// Why a tool can't be added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolError {
    /// A name has 1 to 128 letters, digits, `_`, `-` and `.`, all of ASCII.
    Name(String),
    /// Another tool has this name.
    Twice(String),
    /// The schema can't be used. The text says why.
    Schema(String),
}

impl std::fmt::Display for ToolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolError::Name(name) => write!(f, "{name:?} is no name for a tool"),
            ToolError::Twice(name) => write!(f, "two tools are named {name:?}"),
            ToolError::Schema(why) => write!(f, "the schema of a tool: {why}"),
        }
    }
}

impl std::error::Error for ToolError {}

/// A tool as the agent sees it.
#[derive(Clone, Debug)]
pub struct Tool {
    name: String,
    description: String,
    takes: Value,
    schema: Schema,
    only_reads: bool,
}

impl Tool {
    /// A tool with a name, what the model reads about it, and the JSON Schema of the object that it takes, as a text.
    /// The schema has to say `"type": "object"`, and may use what `json::schema` reads.
    pub fn new(name: &str, description: &str, takes: &str) -> Result<Tool, ToolError> {
        let good = |byte: u8| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte);
        if name.is_empty() || name.len() > 128 || !name.bytes().all(good) {
            return Err(ToolError::Name(name.to_string()));
        }
        let takes = json::decode(takes).map_err(|refused| ToolError::Schema(format!("{} at byte {}", refused.why, refused.at)))?;
        let schema = Schema::read(&takes).map_err(|refused| ToolError::Schema(format!("{} {}", refused.at, refused.why).trim().to_string()))?;
        if takes.get("type").and_then(Value::as_str) != Some("object") {
            return Err(ToolError::Schema("it has to be of the type \"object\"".to_string()));
        }
        Ok(Tool { name: name.to_string(), description: description.to_string(), takes, schema, only_reads: false })
    }

    /// Says that the tool changes nothing, so an agent may call it without asking a person. Nothing checks that.
    pub fn only_reads(mut self) -> Tool {
        self.only_reads = true;
        self
    }

    fn listed(&self) -> Value {
        object([
            ("name", string(&self.name)),
            ("description", string(&self.description)),
            ("inputSchema", self.takes.clone()),
            ("annotations", object([("readOnlyHint", Value::Bool(self.only_reads))])),
        ])
    }
}

type Function = Box<dyn FnMut(&Value) -> Result<Answer, String>>;

/// The tools of a program, and how far the talk with the agent came.
pub struct Server {
    name: String,
    version: String,
    instructions: Option<String>,
    longest_line: usize,
    tools: Vec<(Tool, Function)>,
    has_begun: bool,
}

impl Server {
    /// `name` and `version` are those of your program, for the agent to show.
    pub fn new(name: &str, version: &str) -> Server {
        Server {
            name: name.to_string(),
            version: version.to_string(),
            instructions: None,
            longest_line: LONGEST_LINE,
            tools: Vec::new(),
            has_begun: false,
        }
    }

    /// What a model should know about the tools together.
    pub fn instructions(mut self, text: &str) -> Server {
        self.instructions = Some(text.to_string());
        self
    }

    /// The most bytes of one message. It is 4 MB unless you say another.
    pub fn longest_line(mut self, bytes: usize) -> Server {
        self.longest_line = bytes;
        self
    }

    /// Adds a tool. The function gets an object that fits the schema of the tool. An `Err` goes to the model as the
    /// answer of a call that failed, so that it can try something else: write in it what helps, and no secret. A
    /// function that panics ends the program.
    pub fn tool(mut self, tool: Tool, function: impl FnMut(&Value) -> Result<Answer, String> + 'static) -> Result<Server, ToolError> {
        if self.tools.iter().any(|(other, _)| other.name == tool.name) {
            return Err(ToolError::Twice(tool.name));
        }
        self.tools.push((tool, Box::new(function)));
        Ok(self)
    }

    /// Answers one message, or gives nothing when it wants no answer.
    pub fn answer(&mut self, message: &[u8]) -> Option<Value> {
        match rpc::read(message) {
            Ok(Message::Request { id, method, params }) => Some(match self.request(&method, &params) {
                Ok(result) => reply(&id, result),
                Err((code, why)) => refusal(&id, code, &why),
            }),
            // `notifications/initialized` changes nothing here, and this server asks for nothing.
            Ok(Message::Notice { .. } | Message::Answer { .. }) => None,
            Err(refused) => Some(refused),
        }
    }

    /// Serves until the input ends. The output has to be for this alone: a program that serves over standard output
    /// prints what it has to say with `eprintln!`.
    pub fn run(&mut self, mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
        while let Some(line) = rpc::read_line(&mut input, self.longest_line)? {
            let answer = match line {
                Line::Text(message) => self.answer(&message),
                Line::TooLong => Some(refusal(&Value::Null, INVALID_REQUEST, &format!("a message has {} bytes at most", self.longest_line))),
            };
            if let Some(answer) = answer {
                rpc::write_line(&mut output, &answer)?;
            }
        }
        Ok(())
    }

    /// Serves over the standard input and output of the program.
    pub fn serve(&mut self) -> io::Result<()> {
        self.run(io::stdin().lock(), io::stdout().lock())
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, (i32, String)> {
        match method {
            "ping" => Ok(Value::Object(Object::new())),
            "initialize" if self.has_begun => Err((INVALID_REQUEST, "`initialize` comes once".to_string())),
            "initialize" => self.begin(params),
            _ if !self.has_begun => Err((INVALID_REQUEST, "`initialize` comes first".to_string())),
            "tools/list" => {
                // The list comes whole, so no cursor was ever given.
                if params.get("cursor").is_some() {
                    return Err((INVALID_PARAMS, "there is no such page".to_string()));
                }
                Ok(object([("tools", Value::Array(self.tools.iter().map(|(tool, _)| tool.listed()).collect()))]))
            }
            "tools/call" => self.call(params),
            _ => Err((UNKNOWN_METHOD, format!("there is no method {method:?}"))),
        }
    }

    fn begin(&mut self, params: &Value) -> Result<Value, (i32, String)> {
        let Some(asked) = params.get("protocolVersion").and_then(Value::as_str) else {
            return Err((INVALID_PARAMS, "`protocolVersion` is missing".to_string()));
        };
        // For a version that is not spoken here the newest one is the answer, and the client says if it takes that.
        let version = VERSIONS.iter().find(|&&version| version == asked).unwrap_or(&VERSIONS[0]);
        self.has_begun = true;
        let mut said = Object::new();
        said.push(("protocolVersion".to_string(), string(version)));
        said.push(("capabilities".to_string(), object([("tools", object([("listChanged", Value::Bool(false))]))])));
        said.push(("serverInfo".to_string(), object([("name", string(&self.name)), ("version", string(&self.version))])));
        if let Some(text) = &self.instructions {
            said.push(("instructions".to_string(), string(text)));
        }
        Ok(Value::Object(said))
    }

    fn call(&mut self, params: &Value) -> Result<Value, (i32, String)> {
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return Err((INVALID_PARAMS, "`name` is missing".to_string()));
        };
        let Some((tool, function)) = self.tools.iter_mut().find(|(tool, _)| tool.name == name) else {
            return Err((INVALID_PARAMS, format!("there is no tool {name:?}")));
        };
        let nothing = Value::Object(Object::new());
        let given = params.get("arguments").unwrap_or(&nothing);
        // Arguments that do not fit are an answer of the tool, and not an error of the protocol, so that the model reads
        // what was wrong and tries again.
        let issues = tool.schema.validate(given);
        let said = if issues.is_empty() {
            function(given)
        } else {
            let lines: Vec<String> = issues.iter().map(|it| format!("{}: {}", if it.path.is_empty() { "arguments" } else { &it.path }, it.why)).collect();
            Err(lines.join("\n"))
        };
        let (text, structured, failed) = match said {
            Ok(Answer::Text(text)) => (text, None, false),
            Ok(Answer::Object(it)) => {
                let it = Value::Object(it);
                (json::encode(&it), Some(it), false)
            }
            Err(why) => (why, None, true),
        };
        let mut result = Object::new();
        result.push(("content".to_string(), Value::Array(vec![object([("type", string("text")), ("text", string(&text))])])));
        if let Some(structured) = structured {
            result.push(("structuredContent".to_string(), structured));
        }
        result.push(("isError".to_string(), Value::Bool(failed)));
        Ok(Value::Object(result))
    }
}
