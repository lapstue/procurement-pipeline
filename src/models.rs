use serde::Serialize;
use serde::Deserialize;

#[derive(Deserialize, Serialize, Debug)]
pub struct SupplierLines {
    pub Supplier: String,
    pub SupplierNameOriginal: String,
    pub SupplierCountry: String,
    pub VatID: String,
    pub NACE: String,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct TransactionLines {
    pub InvoiceNumber: String,
    pub Supplier: String,
    pub InvoiceDate: Option<chrono::DateTime<chrono::Utc>>,
    pub DueDate: Option<chrono::DateTime<chrono::Utc>>,
    pub TransactionValueNOK: f32,
    pub SpendCategoryL1: String,
    pub SpendCategoryL2: String,
    pub SpendCategoryL3: String,
    pub SpendCategoryL4: String,
}

#[derive(serde::Deserialize, Debug)]
pub struct Record {
    #[serde(rename = "Supplier")]
    pub Supplier: String,
    #[serde(rename = "Supplier name (original)")]
    pub SupplierNameOriginal: String,
    #[serde(rename = "Invoice number")]
    pub InvoiceNumber: String,
    #[serde(rename = "Invoice date")]
    pub InvoiceDate: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(rename = "Due date")]
    pub DueDate: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(rename = "Description (Spend table)")]
    pub Description: String,
    #[serde(rename = "Supplier Country")]
    pub SupplierCountry: String,
    #[serde(rename = "VAT Id")]
    pub VatID: String,
    #[serde(rename = "NACE")]
    pub NACE: String,
    #[serde(rename = "Transaction value NOK")]
    pub TransactionValueNOK: f32,
    #[serde(rename = "Spend Category L1")]
    pub SpendCategoryL1: String,
    #[serde(rename = "Spend Category L2")]
    pub SpendCategoryL2: String,
    #[serde(rename = "Spend Category L3")]
    pub SpendCategoryL3: String,
    #[serde(rename = "Spend Category L4")]
    pub SpendCategoryL4: String,
    #[serde(rename = "Org structure L1")]
    pub OrgStructureL1: String,
    #[serde(rename = "Org structure L2")]
    pub OrgStructureL2: String,
    #[serde(rename = "Org structure L3")]
    pub OrgStructureL3: String,

}