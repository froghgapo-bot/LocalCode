use async_trait::async_trait;

use std::collections::HashMap;

#[async_trait]
pub trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> serde_json::Value;
    async fn execute(&self, args: serde_json::Value) -> Result<String, String>;
}

pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
        };
        registry.register_all();
        registry
    }

    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        self.tools.insert(tool.name().to_string(), Box::new(tool));
    }
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|b| b.as_ref())
    }

    pub fn all(&self) -> Vec<&dyn Tool> {
        let mut vector: Vec<&dyn Tool> = Vec::new();
        for tool in self.tools.values() {
            vector.push(tool.as_ref());
        }
        vector
    }
}

include!(concat!(env!("OUT_DIR"), "/tools_generated.rs"));
