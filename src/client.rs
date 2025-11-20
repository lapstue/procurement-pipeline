use reqwest::Client;
use crate::models::{SupplierLines, TransactionLines};


pub async fn post_suppliers(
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

pub async fn post_transactions(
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