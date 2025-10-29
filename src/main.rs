mod app;

use anyhow::Result;

use app::App;

fn main() -> Result<()> {
    let mut app: App = App::new();
    app.run()?;
    
    Ok(())
}
