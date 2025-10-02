use jimaku::providers::opensubtitles::OpenSubtitleProvider;
use jimaku::utils::file::File;
use jimaku::utils::lang::Lang;
use std::env;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Check if we have the required environment variables
    let api_key = env::var("OPENSUBTITLES_API_KEY")
        .map_err(|_| "Please set the OPENSUBTITLES_API_KEY environment variable")?;
    
    let app_name = env::var("OPENSUBTITLES_API_APP_NAME")
        .map_err(|_| "Please set the OPENSUBTITLES_API_APP_NAME environment variable")?;

    // Create a file object (this would normally be a real file path)
    let file_path = PathBuf::from("/path/to/your/video/file.mp4");
    let language = Lang { code: "eng".to_string() };
    
    // Create file object
    let file = File::new(file_path, language.clone(), "search".to_string());
    
    // Create OpenSubtitles provider
    let provider = OpenSubtitleProvider::new(file)?;
    
    println!("Searching for English subtitles for the file...");
    println!("App name: {}", app_name);
    println!("API key is set (length: {})", api_key.len());
    
    Ok(())
}