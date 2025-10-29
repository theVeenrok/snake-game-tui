pub struct App {
    is_running: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            is_running: false,
        }
    }
    
    pub fn run(&mut self, ) {
        self.is_running = true;
        
        while self.is_running {
            println!("Running the game...");
        }
    }
    
    fn exit(&mut self) {
        self.is_running = false;
    }
}
