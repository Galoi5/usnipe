use reqwest::Client;
use std::env;
use std::time::Duration;

mod utils;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 || (args[1] != "-u" && args[1] != "--usernames") {
        eprintln!("Error: \n\tUsage: usnipe -u <usernames.csv>");
        return;
    }
    let path = &args[2];

    println!("                                                                                                    
                                                                                                    
                                                       iiii                                         
                                                      i::::i                                        
                                                       iiii                                         
                                                                                                    
uuuuuu    uuuuuu      ssssssssss   nnnn  nnnnnnnn    iiiiiiippppp   ppppppppp       eeeeeeeeeeee    
u::::u    u::::u    ss::::::::::s  n:::nn::::::::nn  i:::::ip::::ppp:::::::::p    ee::::::::::::ee  
u::::u    u::::u  ss:::::::::::::s n::::::::::::::nn  i::::ip:::::::::::::::::p  e::::::eeeee:::::ee
u::::u    u::::u  s::::::ssss:::::snn:::::::::::::::n i::::ipp::::::ppppp::::::pe::::::e     e:::::e
u::::u    u::::u   s:::::s  ssssss   n:::::nnnn:::::n i::::i p:::::p     p:::::pe:::::::eeeee::::::e
u::::u    u::::u     s::::::s        n::::n    n::::n i::::i p:::::p     p:::::pe:::::::::::::::::e 
u::::u    u::::u        s::::::s     n::::n    n::::n i::::i p:::::p     p:::::pe::::::eeeeeeeeeee  
u:::::uuuu:::::u  ssssss   s:::::s   n::::n    n::::n i::::i p:::::p    p::::::pe:::::::e           
u:::::::::::::::uus:::::ssss::::::s  n::::n    n::::ni::::::ip:::::ppppp:::::::pe::::::::e          
 u:::::::::::::::us::::::::::::::s   n::::n    n::::ni::::::ip::::::::::::::::p  e::::::::eeeeeeee  
  uu::::::::uu:::u s:::::::::::ss    n::::n    n::::ni::::::ip::::::::::::::pp    ee:::::::::::::e  
    uuuuuuuu  uuuu  sssssssssss      nnnnnn    nnnnnniiiiiiiip::::::pppppppp        eeeeeeeeeeeeee  
                                                             p:::::p                                
                                                             p:::::p                                
                                                            p:::::::p                               
                                                            p:::::::p                               
                                                            p:::::::p                               
                                                            ppppppppp                               
                                                                                                    ");
    println!("v0.0.1");
    println!("author: asuka");
    println!("--------------------------------");

    let client = Client::new();

    println!("Client created");
    println!("Loading usernames from: {}", path);
    match utils::load_usernames_from_csv(path) {
        Ok(usernames) => {
            println!("Usernames loaded");
            println!("Checking usernames...");
            println!("--------------------------------");

            let interval_seconds = utils::calc_interval_seconds(&usernames); // rate limit at 600 calls per 10 minutes
            let interval = Duration::from_secs(interval_seconds);

            loop {
                utils::check_usernames(&client, &usernames).await;
                tokio::time::sleep(interval).await;
            }
        }
        Err(e) => {
            eprintln!("Error loading usernames: {}", e);
        }
    }
}
