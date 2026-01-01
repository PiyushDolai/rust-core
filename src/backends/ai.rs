pub trait AIEngine {
    fn generate(&self, prompt: &str) -> String;
}