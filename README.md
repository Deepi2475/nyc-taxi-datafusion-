# NYC Taxi 2025 Data Analysis (Rust + DataFusion)

This project was built using Rust and Apache DataFusion to analyze NYC Yellow Taxi trip data for the year 2025.  
The program reads multiple Parquet files and runs a few aggregations to understand trip patterns and payment behavior.

## Dataset

The dataset comes from the NYC Taxi and Limousine Commission (TLC).

Trip record data:
https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page

Data dictionary:
https://www.nyc.gov/assets/tlc/downloads/pdf/data_dictionary_trip_records_yellow.pdf

For this project, I downloaded the **Yellow Taxi trip data for all months of 2025**.

These Parquet files are stored locally on my computer and are **not included in this repository** because the files are large.

Example location on my machine:
C:\Users\LENOVO\OneDrive\Desktop\NYC_taxi_2025_data\Yellow_records 


## Running the project

Before running the program, the location of the taxi data folder needs to be set as an environment variable.

In PowerShell:
$env:TAXI_DATA_DIR="C:\Users\LENOVO\OneDrive\Desktop\NYC_taxi_2025_data\Yellow_records" 


Then run the program with:
cargo run 


The program loads all Parquet files and prints the aggregation results in the terminal.

## Aggregations

Two main aggregations are implemented in this project.

**Aggregation 1 – Trips and revenue by month**

Trips are grouped by the pickup month using the `tpep_pickup_datetime` column.  
For each month the program calculates:

- total number of trips
- total revenue
- average fare

**Aggregation 2 – Tip behavior by payment type**

Trips are grouped by `payment_type`.  
For each payment type the program calculates:

- trip count
- average tip amount
- tip rate (total tips divided by total amount) 

## Example Output

Example program output is shown below.

![Program Output](screenshots/output.png) 