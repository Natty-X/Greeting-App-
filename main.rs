use std::io;

fn read_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

   input.trim().to_string()
}

fn prompt_push(prompt: &str, bio_data: &mut Vec<String>) {
    println!("{}", prompt);

    let input = read_input();
    bio_data.push(input);
}
fn main() {
    let mut user_input = Vec::new();
    
    println!("\nHi there 😀️, you are welcome to this greeting app.\n\t Enter your bio data for recognition" );
     prompt_push("\nFullname", &mut user_input);
     prompt_push("\nusername", &mut user_input);
     prompt_push("\nDate of birth", &mut user_input);
     prompt_push("\nNationality", &mut user_input);
     prompt_push("\nEmail address", &mut user_input);
     prompt_push("\nGender", &mut user_input);



    println!("your Bio_Data  is {:#?}, \n\nWelcome to Nattys greeting app😊️😊️, \n\nThanks for using this application🤗️", user_input);
}
