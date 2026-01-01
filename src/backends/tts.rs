pub trait TextToSpeech {
    fn speak(&self, text: &str);
}