fn main() {
    let nama_variable = "Predefined Variable";
    println!("Isi dari variable adalah: {}", nama_variable);

    // Mutable variable
    let mut message_number = 1;
    let message1 = "hello";
    println!("message number {}: {}", message_number, message1);

    message_number = 2;
    let message2 = "world";
    println!("message number {}: {}", message_number, message2);
    
    // Argument parameter macro println!
    let mut message_number = 1;
    let message1 = "hello";
    println!("message number {}: {}", message_number, message1);

    message_number = 2;
    let message2 = "world";
    println!("message number {}: {}", message_number, message2);

    message_number = 3;
    let message3: i8 = 24;
    println!("message number {1}: {0}", message3, message_number);

    // Metode Type Inference

    let _var1 = "hello"; // compiler akan secara cerdas mendeteksi var1 tipe data nya string
    let _var2 = 12;     // compiler akan secara cerdas mendeteksi var2 tipe data nya numerik

// A.4.5. Deklarasi variabel tanpa predefined value
    let message_number: i32;
    message_number = 1;
    println!("message number {}", message_number);

// A.4.6. Deklarasi banyak variabel dalam satu statement
    // Cara 1
    let (var1, var2) = (24, "hello");
    println!("var1: {0}", var1); // hasilnya => var1: 24
    println!("var2: {0}", var2); // hasilnya => var2: hello

    // Cara 2
    let (var3, var4): (i8, i8) = (32, 12);
    println!("var3: {0}", var3); // hasilnya => var3: 32
    println!("var4: {0}", var4); // hasilnya => var4: 12

    // Cara 3
    let (var5, mut var6, var7): (i8, i8, i8) = (64, 12, 4);
    println!("var5: {0}", var5); // hasilnya => var5: 64
    println!("var6: {0}", var6); // hasilnya => var6: 12
    var6 = 24;
    println!("var6: {0}", var6); // hasilnya => var6: 24
    println!("var7: {0}", var7); // hasilnya => var7: 4

// A.4.7. Deklarasi variabel dengan tipe data ditentukan dari value
    // Without seperator
    let data1 = 24i8;
    println!("data1: {0}", data1); // hasilnya => data1: 24
    // Use _ to seperate them
    // With seperator
    let data1 = 24_i8;
    println!("data1: {0}", data1); // hasilnya => data1: 24

// A.4.8. Variable Shadowing
    let x = 5;
    println!("x: {}", x); // hasilnya => x: 5

    let x = x + 1;
    println!("x: {}", x); // hasilnya => x: 6

// A.4.9. Variabel _
    let _ = run_something();

}

fn run_something() -> i32 {
    println!("run something");
    24
}