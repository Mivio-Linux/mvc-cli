use mvc_core::{Repository, User};
use std::{env, fs, io::{self, Write}, path::{Path, PathBuf}};
use serde_json::{Value};
use colored::Colorize;

  //            //
 // CONSTANTES //
//            //
// Paths
const MVC_FOLDER: &str = ".mvc";
const IGNORE_FILE_PATH: &str = ".mvcignore";
const USER_INFO_DIR: &str = ".muc"; // mivio user configs
const USER_INFO_FILE: &str = "user.json";
// Other
const STANDARD_IGNORE: &str = 
".mvc
.mvcignore";
const USER_INFOS: [&str;2] = ["email", "name"];
const BIN_NAME: &str = env!("CARGO_PKG_NAME");
  //           //
 // FUNCTIONS //
//           //
/// проверяет, есть ли инфа о пользователе (см константу USER_INFOS для подробности о инфе)
fn is_user_info(home: &Path) -> bool {
        let full_path = home.join(USER_INFO_DIR).join(USER_INFO_FILE); // то сделай полный путь до файла
        if full_path.exists() { // если он существует
            return true; 
        } else { 
            return false;
        }
    }
    

/// Создает .mvcignore
fn create_ignore() -> Result<(), io::Error> {
    let mut ignore = fs::File::create(IGNORE_FILE_PATH)?;
    ignore.write(STANDARD_IGNORE.as_bytes())?;
    Ok(())
}
/// запись в user.json
fn write_to_user(user: &User, file: &mut fs::File) -> Result<(), io::Error>{
    let json_format: String = serde_json::to_string(user)?; // создай json в строку
    file.write(json_format.as_bytes())?; // запиши в него наш json
    Ok(())
}
/// Меняем данные пользователя.
fn config_user(target:&str, data: &str, home: &Path) -> Result<(), io::Error> {
    if is_user_info(home) { // если существуют данные пользователя
            let path = home.join(USER_INFO_DIR).join(USER_INFO_FILE);

            let file = fs::read_to_string(&path)?; // читаем пользователя
            let mut value: Value = serde_json::from_str(&file)?; // парсим json
            if USER_INFOS.contains(&target) { // если target есть в USER_INFOS
                value[target] = Value::String(data.to_string()); //то измени пункт json под названием [target] на data
                fs::write(path, serde_json::to_string(&value)?)?; // и запиши его обратно
            } else {
                return Err(io::Error::new(io::ErrorKind::InvalidInput,format!("invalid parameter {target}, available: {:?}", USER_INFOS))) // если например ввели emial а не email то верни ошибку
            }
        }
     else { // если нет данных о юзере
            let path = home.join(USER_INFO_DIR);
            fs::create_dir_all(&path)?; //создаем путь до файла
            let mut info = fs::File::create(&path.join(USER_INFO_FILE))?; // создай файл
            if target == "name" { // если target будет равен имени
                let user = User::new_from_name(data); // то создай нового пользователя из имени
                write_to_user(&user, &mut info)?;
            } else if target == "email" {
                let user = User::new_from_email(data);
                write_to_user(&user, &mut info)?;
            } else {
                return Err(io::Error::new(io::ErrorKind::InvalidInput,format!("invalid parameter {target}, available: {:?}", USER_INFOS))) // если например ввели emial а не email то верни ошибку
            }
    println!("Success!");
}
Ok(())
}

/// получение данных пользователя
fn get_user(home: &Path) -> Result<mvc_core::User, io::Error>{
    println!("{}", home.display());
    let path = home.join(USER_INFO_DIR).join(USER_INFO_FILE);
    
    if is_user_info(home) {
        let file = fs::read_to_string(path)?;
        let value: Value = serde_json::from_str(&file)?;
        
        let email = value["email"].as_str().ok_or_else(||
            io::Error::new(
                io::ErrorKind::Other,
                "Failed to convert serde_json::Value::String to &str"))?.to_string();
        let name = value["name"].as_str().ok_or_else(||
            io::Error::new(
                io::ErrorKind::Other,
                "Failed to convert serde_json::Value::String to &str"))?.to_string();
        let usr = mvc_core::User {
            email: email,
            name: name
        };
        Ok(usr)
    } else {
        Err(io::Error::new(io::ErrorKind::NotFound, format!("No user information found. Search path: {}\nTry execute:
    mvc cfg -h    - to see avalible targets", path.display())))
    }
}

/// Проверяет в репозитории ли мы
fn is_in_repo() -> Result<bool, io::Error> {
    let folder = fs::exists(".mvc");
    folder
}
/// Получает ignore
fn get_ignore() -> Result<Vec<String>, io::Error> {
    if !is_in_repo()? {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Not in repo"));
    }
    let ignore = fs::read_to_string(IGNORE_FILE_PATH)?;
    let str_vec: Vec<&str> = ignore.split("\n").collect();
    let string_vec: Vec<String> = str_vec.into_iter().map(|s| s.to_string()).collect();
    Ok(string_vec)
}

/// Вывод всех снапшотов с их инфой
fn read_all_snaps() -> Result<(), std::io::Error> {
    if !is_in_repo()? {
        return Err(io::Error::new(io::ErrorKind::NotFound, "Not in repo"));
    }
    let mut paths: Vec<_> = fs::read_dir(Path::new(MVC_FOLDER).join(mvc_core::SNAP_METADATA_PATH))?.filter_map(|entry| entry.ok())
        .collect();
    paths.sort_by_key(|key| {
        key.file_name()
    });
    for path in paths {
        let file_name = path.file_name();
        let file = fs::read_to_string(path.path())?;
        let value: Value = serde_json::from_str(&file)?;
        let pretty_name = file_name.to_str().unwrap_or("ERROR").replace(".json", "");
        println!("{}: {}
{}:        {}
Message:     {}
{}:       {}
{}:    {}
----", "Snapshot ID".bright_cyan(), pretty_name,"Hash".bright_purple(), value["hash"],value["message"],  "Email".green(), value["email"], "Username".yellow(), value["name"]);
        }
    Ok(())
}
/// основная функция.
fn run() -> Result<(), std::io::Error>  {
    let home = std::env::home_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "unable to get home dir"))?;
    let repo = Repository::new(MVC_FOLDER);
    let args: Vec<String> = std::env::args().collect();
    let version = || {println!("{} v{}. Licensed under {} license\nAuthor: {}", BIN_NAME.bright_green(), env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_LICENSE"), env!("CARGO_PKG_AUTHORS").replace(":", ", "))};
    let usage = || println!(
"Usage:
    mvc [-v | --version] [-h | --help] <command> [<args>]
Commands:
    cfg <target> <value> - updates your configuration
    init                 - initialize a new repository
    log                  - display all snapshots
    return <id>          - returns to <id> snapshot
    save <message>       - saves snapshot");
    let cfg_help = ||println!(
"mvc <target> <value>
avalible targets:
    {}", USER_INFOS.join(", ")
    );
    if args.len() == 2 {
        if args[1] == "init" {
            if is_in_repo()? {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "Repository already exists."));
            }
            create_ignore()?;
            repo.init()?;
            println!("Repository initialized! To create the first snapshot, run: mvc save Initial");
            if !is_user_info(&home) {
                eprintln!(
"[{}] To create the first snapshot, you must configure your user information:
    mvc cfg name your_name
    mvc cfg email your@email", "WARNING".bright_yellow())
            }
            // init()?;
        } else if args[1] == "log" {
            read_all_snaps()?;
        } else if args[1] == "--version" || args[1] == "-v"{
            version()
        } else{usage()}
    } else if args.len() >= 3 {
        if args[1] == "return" {
            let id:Option<u32>= args[2].parse().ok();
            let id = id.ok_or_else(|| io::Error::new(io::ErrorKind::Other, "Failed to parse id"))?;
            println!("[MESSAGE] {}", repo.return_snapshot(id, &PathBuf::from("."), &get_ignore()?)?);
        } else if args[1] == "save" {
            if !is_user_info(&home) {
                return Err(io::Error::new(io::ErrorKind::NotFound, 
"User information not found. Configure your user information:
    mvc cfg name your_name
    mvc cfg email your@email"));
            }
            repo.save_snapshot(&args[2..].join(" "), get_ignore()?, &get_user(&home)?, ".")?;
        }else if args.len() != 4 && args.len() > 1 && args[1] == "cfg"{cfg_help()} // если аргументов не 4 (считая назву проги), но больше трех и 2 аргумент cfg
        else if args.len() == 4 || args[1] == "cfg"{
            config_user(&args[2], &args[3],&home)?;
        } else {usage()} 
    } else {usage()}
    Ok(())
}
fn main() {
    if let Err(e) = run() { // если Err(e) [(e это io::Error)] будет равен вызванной функции run()
        eprintln!("[{}] {}","ERROR".red(), e); // то выведи e (ошибку)
        std::process::exit(1); // и заверши выполнение с кодом 1
    }
}
  //       //
 // TESTS //
//       //
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn get_user_test() -> Result<(), io::Error> {
        config_user("email", "foo123", Path::new("."))?;
        //println!("{:?}", fs::read_to_string("./.muc/user.json"));
        let usr = get_user(Path::new("."))?;
        fs::remove_dir_all(".muc")?;
        assert_eq!(usr, mvc_core::User::new_from_email("foo123"));

        Ok(())
    }
}