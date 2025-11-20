use std::{collections::HashMap, fs::File};
use crate::models::{Record, SupplierLines, TransactionLines};

pub fn read_raw_records() -> Vec<Record> {
    let file = File::open("data/2025_case_data.csv").unwrap();
    let mut reader = csv::ReaderBuilder::new().delimiter(b';').from_reader(file);

    let mut records: Vec<Record> = Vec::new();

    for row in reader.deserialize() {
        let record: Record = row.unwrap();
        records.push(record);
    }

    records
}

pub fn convert_raw_records_to_supplier_lines(raw_records: &Vec<Record>) -> Vec<SupplierLines> {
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

pub fn convert_raw_records_to_transaction_lines(raw_records: &Vec<Record>) -> Vec<TransactionLines> {
    let mut map: HashMap<String, TransactionLines> = HashMap::new();
    for r in raw_records {
        let key = r.InvoiceNumber.clone();
        map.insert(
            key,
            TransactionLines {
                InvoiceNumber: r.InvoiceNumber.clone(),
                Supplier: r.Supplier.clone(),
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

