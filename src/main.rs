mod models;
mod parser;
mod client;
use tokio;

#[tokio::main]
async fn main() {
    //Step 1. Read the csv file and parse the raw record lines
    let raw_records = parser::read_raw_records();
    //Step 2. Seperate the raw record lines into supplier lines
    let supplier_lines = parser::convert_raw_records_to_supplier_lines(&raw_records);
    //Step 3. Seperate the raw record lines into transactionlines
    let transaction_lines = parser::convert_raw_records_to_transaction_lines(&raw_records);
    //Step 4. Take all the supplier lines, and post them against the backend REST API
    client::post_suppliers(supplier_lines, "http://127.0.0.1:3000").await.unwrap();
    //Step 5. Take all the transaction lines, and post them against the backend REST API
    client::post_transactions(transaction_lines, "http://127.0.0.1:3000").await.unwrap();


}


