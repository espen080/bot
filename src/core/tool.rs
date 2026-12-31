pub trait Tool {
    fn name(&self) -> &str;
    fn call(&self, arguments: &str) -> Result<String, String>;
}
