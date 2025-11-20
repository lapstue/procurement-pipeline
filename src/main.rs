use std::{collections::HashMap, fs::File};
use reqwest::Client;
use serde::Serialize;
use serde::Deserialize;
use tokio;

#[tokio::main]
async fn main() {
    //Step 1. Read the csv file and parse the raw record lines
    let raw_records = read_raw_records();
    //Step 2. Seperate the raw record lines into supplier lines
    let supplier_lines = convert_raw_records_to_supplier_lines(&raw_records);
    //Step 3. Seperate the raw record lines into transactionlines
    let transaction_lines = convert_raw_records_to_transaction_lines(&raw_records);
    //Step 4. Take all the supplier lines, and post them against the backend REST API
    post_suppliers(supplier_lines, "http://127.0.0.1:3000").await.unwrap();
    //Step 5. Take all the transaction lines, and post them against the backend REST API
    post_transactions(transaction_lines, "http://127.0.0.1:3000").await.unwrap();


}

fn read_raw_records() -> Vec<Record> {
    let file = File::open("data/2025_case_data.csv").unwrap();
    let mut reader = csv::ReaderBuilder::new().delimiter(b';').from_reader(file);

    let mut records: Vec<Record> = Vec::new();

    for row in reader.deserialize() {
        let record: Record = row.unwrap();
        records.push(record);
    }

    records
}

fn convert_raw_records_to_supplier_lines(raw_records: &Vec<Record>) -> Vec<SupplierLines> {
    let mut map: HashMap<String, SupplierLines> = HashMap::new();
    for r in raw_records {
        let key = r.Supplier.clone();
        map.insert(
            key,
            SupplierLines {
                Supplier: r.Supplier.clone(),
                SupplierNameOriginal: r.SupplierNameOriginal.clone(),
                SupplierCountry: r.SupplierCountry.clone(),
                VatID: r.VatID.clone(),
                NACE: r.NACE.clone(),
            },
        );
    }
    return map.into_values().collect();
}

fn convert_raw_records_to_transaction_lines(raw_records: &Vec<Record>) -> Vec<TransactionLines> {
    let mut map: HashMap<String, TransactionLines> = HashMap::new();
    for r in raw_records {
        let key = r.InvoiceNumber.clone();
        map.insert(
            key,
            TransactionLines {
                InvoiceNumber: r.InvoiceNumber.clone(),
                InvoiceDate: r.InvoiceDate,
                DueDate: r.DueDate,
                TransactionValueNOK: r.TransactionValueNOK,
                SpendCategoryL1: r.SpendCategoryL1.clone(),
                SpendCategoryL2: r.SpendCategoryL2.clone(),
                SpendCategoryL3: r.SpendCategoryL3.clone(),
                SpendCategoryL4: r.SpendCategoryL4.clone(),
            },
        );
    }
    return map.into_values().collect();
}

async fn post_suppliers(
    suppliers: Vec<SupplierLines>,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    for supplier in suppliers {
        let url = format!("{}/suppliers", base_url);

        let resp = client
            .post(&url)
            .json(&supplier)
            .send()
            .await?;

        if !resp.status().is_success() {
            eprintln!(
                "Failed to send supplier {:?}: status {}",
                supplier.Supplier,
                resp.status()
            );
        } else {
            println!("Sent supplier {:?}", supplier.Supplier);
        }
    }

    Ok(())
}

async fn post_transactions(
    transactions: Vec<TransactionLines>,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    for transaction in transactions {
        let url = format!("{}/transactions", base_url);

        let resp = client
            .post(&url)
            .json(&transaction)
            .send()
            .await?;

        if !resp.status().is_success() {
            eprintln!(
                "Failed to send transaction {:?}: status {}",
                transaction.InvoiceNumber,
                resp.status()
            );
        } else {
            println!("Sent transaction {:?}", transaction.InvoiceNumber);
        }
    }

    Ok(())
}

#[derive(Deserialize, Serialize, Debug)]
struct SupplierLines {
    Supplier: String,
    SupplierNameOriginal: String,
    SupplierCountry: String,
    VatID: String,
    NACE: String,
}

#[derive(Deserialize, Serialize, Debug)]
struct TransactionLines {
    InvoiceNumber: String,
    InvoiceDate: Option<chrono::DateTime<chrono::Utc>>,
    DueDate: Option<chrono::DateTime<chrono::Utc>>,
    TransactionValueNOK: f32,
    SpendCategoryL1: String,
    SpendCategoryL2: String,
    SpendCategoryL3: String,
    SpendCategoryL4: String,
}

#[derive(serde::Deserialize, Debug)]
struct Record {
    #[serde(rename = "Supplier")]
    Supplier: String,
    #[serde(rename = "Supplier name (original)")]
    SupplierNameOriginal: String,
    #[serde(rename = "Invoice number")]
    InvoiceNumber: String,
    #[serde(rename = "Invoice date")]
    InvoiceDate: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(rename = "Due date")]
    DueDate: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(rename = "Description (Spend table)")]
    Description: String,
    #[serde(rename = "Supplier Country")]
    SupplierCountry: String,
    #[serde(rename = "VAT Id")]
    VatID: String,
    #[serde(rename = "NACE")]
    NACE: String,
    #[serde(rename = "Transaction value NOK")]
    TransactionValueNOK: f32,
    #[serde(rename = "Spend Category L1")]
    SpendCategoryL1: String,
    #[serde(rename = "Spend Category L2")]
    SpendCategoryL2: String,
    #[serde(rename = "Spend Category L3")]
    SpendCategoryL3: String,
    #[serde(rename = "Spend Category L4")]
    SpendCategoryL4: String,
    #[serde(rename = "Org structure L1")]
    OrgStructureL1: String,
    #[serde(rename = "Org structure L2")]
    OrgStructureL2: String,
    #[serde(rename = "Org structure L3")]
    OrgStructureL3: String,

}
