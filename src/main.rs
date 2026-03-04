use datafusion::arrow::util::pretty::pretty_format_batches;
use datafusion::prelude::*;
use std::env;

// Aggregates for DataFrame API
use datafusion::functions_aggregate::expr_fn::{avg, count, sum};

// date_trunc for DataFrame API (month grouping)
use datafusion::functions::datetime::expr_fn::date_trunc;

// ===============================
// Project constants
// ===============================
const TABLE_NAME: &str = "yellow";
const YEAR_PATTERN: &str = "yellow_tripdata_2025-*.parquet";
const PREVIEW_ROWS: usize = 5; 

#[tokio::main]
async fn main() -> datafusion::error::Result<()> { 
    println!("NYC TLC Yellow Taxi 2025 Analysis (Rust + DataFusion)");
    println!("------------------------------------------------------");
    println!(); 

    // Read taxi dataset path from environment variable
    let taxi_dir = env::var("TAXI_DATA_DIR").expect("TAXI_DATA_DIR is not set");

    let parquet_path = format!("{}/yellow_tripdata_2025-*.parquet", taxi_dir);

    println!("Reading parquet files from:\n{}\n", parquet_path);

    // Create DataFusion session
    let ctx = SessionContext::new();

    // Register parquet files
    ctx.register_parquet("yellow", &parquet_path, ParquetReadOptions::default())
        .await?;

    // -------------------------------------------------------
    // Sanity check
    // ------------------------------------------------------- 
    println!("===============================");
    println!("Sanity Check (first {PREVIEW_ROWS} rows)");
    println!("==============================="); 
    println!("=== Sanity Check (first 5 rows) ==="); 

    let df = ctx.sql("SELECT * FROM yellow LIMIT 5").await?;
    let batches = df.collect().await?;

    println!("{}", pretty_format_batches(&batches)?);
    println!();

    // -------------------------------------------------------
    // Aggregation 1
    // -------------------------------------------------------
    println!("===============================");
    println!("Aggregation 1 (SQL)");
    println!("==============================="); 

    let query1 = r#"
        SELECT
            date_trunc('month', tpep_pickup_datetime) AS pickup_month,
            COUNT(*) AS trip_count,
            SUM(total_amount) AS total_revenue,
            AVG(fare_amount) AS avg_fare
        FROM yellow
        GROUP BY pickup_month
        ORDER BY pickup_month
    "#;

    let df1 = ctx.sql(query1).await?;
    let batches1 = df1.collect().await?;

    println!("{}", pretty_format_batches(&batches1)?);
    println!(); 

// -----------------------------
// Aggregation 1 (DataFrame API)
// -----------------------------
println!("===============================");
println!("Aggregation 1 (DataFrame API)");
println!("==============================="); 

let df_yellow = ctx.table("yellow").await?;

// date_trunc('month', tpep_pickup_datetime) AS pickup_month
let pickup_month_expr =
    date_trunc(lit("month"), col("tpep_pickup_datetime")).alias("pickup_month"); 

let df1_api = df_yellow
    .clone()
    .aggregate(
        vec![pickup_month_expr],
        vec![
            count(lit(1)).alias("trip_count"),
            sum(col("total_amount")).alias("total_revenue"),
            avg(col("fare_amount")).alias("avg_fare"),
        ],
    )?
    .sort(vec![col("pickup_month").sort(true, true)])?; // ASC, nulls last

let batches1_api = df1_api.collect().await?;
println!("{}", pretty_format_batches(&batches1_api)?);
println!();

// -------------------------------------------------------
// Aggregation 2
// -------------------------------------------------------
    println!("=== Aggregation 2 (SQL) ==="); 

    let query2 = r#"
        SELECT
            payment_type,
            COUNT(*) AS trip_count,
            AVG(tip_amount) AS avg_tip_amount,
            SUM(tip_amount) / SUM(total_amount) AS tip_rate
        FROM yellow
        GROUP BY payment_type
        ORDER BY trip_count DESC
    "#;

    let df2 = ctx.sql(query2).await?;
    let batches2 = df2.collect().await?;

    println!("{}", pretty_format_batches(&batches2)?);
    println!();

// -----------------------------
// Aggregation 2 (DataFrame API)
// -----------------------------
println!("=== Aggregation 2 (DataFrame API) ===");

let df_yellow = ctx.table("yellow").await?;

// Step A: only aggregates (NO division here)
let df2_step = df_yellow 
    .clone()
    .aggregate(
        vec![col("payment_type")],
        vec![
            count(lit(1)).alias("trip_count"),
            avg(col("tip_amount")).alias("avg_tip_amount"),
            sum(col("tip_amount")).alias("tip_sum"),
            sum(col("total_amount")).alias("total_sum"),
        ],
    )?;

// Step B: compute tip_rate in SELECT (division allowed here)
let df2_api = df2_step
    .select(vec![
        col("payment_type"),
        col("trip_count"),
        col("avg_tip_amount"),
        (col("tip_sum") / col("total_sum")).alias("tip_rate"),
    ])?
    .sort(vec![col("trip_count").sort(false, true)])?; // DESC, nulls last

let batches2_api = df2_api.collect().await?;
println!("{}", pretty_format_batches(&batches2_api)?);
println!(); 

    println!("All aggregations completed successfully.");

    Ok(())
} 