use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind};

use blog_client::{BlogClient, Transport};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "blog-cli", about = "Blog CLI", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(short, long)]
    grpc: bool,
    #[arg(short, long)]
    server: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    Register {
        #[arg(short, long)]
        email: String,
        #[arg(short, long)]
        username: String,
        #[arg(short, long)]
        password: String,
    },
    Login {
        #[arg(short, long)]
        username: String,
        #[arg(short, long)]
        password: String,
    },
    Create {
        #[arg(short, long)]
        title: String,
        #[arg(short, long)]
        content: String,
    },
    Get {
        #[arg(short, long)]
        id: i64,
    },
    Update {
        #[arg(short, long)]
        id: i64,
        #[arg(short, long)]
        title: String,
        #[arg(short, long)]
        content: String,
    },
    Delete {
        #[arg(short, long)]
        id: i64,
    },
    List {
        #[arg(short, long)]
        limit: Option<i32>,
        #[arg(short, long)]
        offset: Option<i32>,
    },
}

const TOKEN_FILE: &str = ".blog_token";
const DEFAULT_HTTP: &str = "http://127.0.0.1:8080/api";
const DEFAULT_GRPC: &str = "http://localhost:50051/api";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let is_grpc = cli.grpc;
    let default_addr = if is_grpc { DEFAULT_GRPC } else { DEFAULT_HTTP };
    let server_addr = cli.server.unwrap_or(default_addr.into());
    let transport = if is_grpc {
        Transport::Grpc(server_addr)
    } else {
        Transport::Http(server_addr)
    };
    let mut client = BlogClient::new(transport).await?;

    let token = read_token(TOKEN_FILE)?;
    if let Some(token) = token {
        client.set_token(token);
    }

    match cli.command {
        Commands::Register {
            email,
            username,
            password,
        } => {
            println!("Trying to register {} {} {}", email, username, password);
            let response = client.register(username, email, password).await?;
            println!(
                "Register response: {} {}",
                response.username, response.email
            )
        }
        Commands::Login { username, password } => {
            println!("Trying to login {} {}", username, password);
            let response = client.login(username, password).await?;
            println!("Login response: {} {}", response.username, response.token);
            let _ = write_token(TOKEN_FILE, &response.token);
            client.set_token(response.token);
        }
        Commands::List { limit, offset } => {
            println!("Trying to List {:?} {:?}", limit, offset);
            let response = client.list_posts(limit, offset).await?;
            println!("List response: {:?}", response.posts);
        }
        Commands::Get { id } => {
            println!("Trying to Get {}", id);
            let response = client.get_post(id).await?;
            println!("Get response: {:?}", response.post);
        }
        Commands::Create { title, content } => {
            println!("Trying to Create {} {}", title, content);
            let response = client.create_post(title, content).await?;
            println!("Create response: {:?}", response.post);
        }
        Commands::Delete { id } => {
            println!("Trying to Delete {}", id);
            let _ = client.delete_post(id).await?;
            println!("Delete response");
        }
        Commands::Update { id, title, content } => {
            println!("Trying to Update {} {} {}", id, title, content);
            let response = client.update_post(id, title, content).await?;
            println!("Update response: {:?}", response.post);
        }
    }
    Ok(())
}

fn read_token(from_file: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let file = match File::open(from_file) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(e) => return Err(Box::new(e)),
    };

    let mut reader = BufReader::new(file);
    let mut line = String::new();

    reader.read_line(&mut line)?;

    let token = line.trim();
    if token.is_empty() {
        Ok(None)
    } else {
        Ok(Some(token.to_string()))
    }
}

fn write_token(to_file: &str, token: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(to_file, token)?;
    Ok(())
}
