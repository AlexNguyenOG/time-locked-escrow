struct Escrow {
    amount: u64,
}

pub fn run() {
    println!("--- Drill 2: references ---");

//step 1: create escrow with amount 100
let mut escrow = Escrow { amount: 100};

//step 2: borrow it mutably
let amount_ref = &mut escrow.amount;

//step 3: change the amount
*amount_ref = 500;

//step 4: print the amount
println!("amount = {}", escrow.amount);
}