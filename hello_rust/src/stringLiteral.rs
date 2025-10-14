fn main() {
    // A.6.1 String Literal
    let var1: &str = "Hello, Rust!";
    println!("{}", var1);

    // A.6.2 Escape Char user \
    let var2 = "Hello \
    \"Rust!\" \
    and \
    \"World!\"";


    println!("{}", var2);

    // A.6.3 Multiple Line String Literal
    let var3 = "var 3 baris satu
        baris dua
        baris tiga";
    println!("{}", var3);

    let var4 = "var 4 baris satu 
        baris dua
        baris tiga";
    println!("{}", var4);

    // A.6.4 Raw String Literal
    let var5 = r#"
        {
            "name": "Wahyu",
            "gender": "male",
        }
    "#;
    println!("{}", var5);

    let var6 = "
        {
            \"name\": \"cassandra cain\",
            \"gender\": \"female\"
        }
    ";
    println!("{}", var6);

}

