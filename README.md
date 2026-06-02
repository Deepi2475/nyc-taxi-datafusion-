NYC Taxi Data Analysis using Rust & DataFusion

## Project Summary 
This project analyzes NYC TLC Yellow Taxi trip records using Rust and Apache DataFusion to generate business insights related to revenue, passenger activity, and payment behavior. 
     
Project Overview 

This project builds a Rust application that analyzes NYC TLC Yellow Taxi trip data for the year 2025 using Apache DataFusion.

The program reads Parquet files and performs multiple aggregations using both the DataFusion DataFrame API and SQL queries. 

What this project does

Reads NYC Yellow Taxi trip data for the full year 2025 from Parquet files.

Loads all monthly files into DataFusion for analysis.

Performs aggregations using both DataFusion DataFrame API and SQL.

Prints readable results in the terminal showing taxi trip statistics. 

Dataset Source

NYC TLC Yellow Taxi Trip Record Data

https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page 

Data Dictionary

https://www.nyc.gov/assets/tlc/downloads/pdf/data_dictionary_trip_records_yellow.pdf 

How to Download the Data

Visit the NYC TLC dataset page:
https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page 

Download the Yellow Taxi Trip Records for January–December 2025.

Place the downloaded Parquet files in a local folder (for example):  
data/
yellow_tripdata_2025-01.parquet
yellow_tripdata_2025-02.parquet
...
yellow_tripdata_2025-12.parquet 

How to Run the Project
Make sure Rust is installed. 

cargo run

The program will:

Load all 2025 taxi trip Parquet files

Execute the required aggregations

Print the results in the terminal 

Aggregations Performed
Aggregation 1: Trips and Revenue by Month

Groups taxi trips by pickup month.

This aggregation computes:

Total number of trips per month

Total revenue (sum of total_amount)

Average fare (average of fare_amount)

This helps understand seasonal patterns in taxi demand and revenue. 

Aggregation 2: Tip Behavior by Payment Type

Groups trips by payment type.

This aggregation computes:

Number of trips per payment method

Average tip amount

Tip rate (total tips divided by total revenue)

This helps analyze how tipping behavior varies across payment methods. 

Example Output

Below is a screenshot of the terminal output after running the program. 

## Technologies Used
Rust
Apache DataFusion
Parquet
DataFusion SQL
DataFusion DataFrame API 

## Skills Demonstrated

- Data Analysis
- SQL Querying
- Data Engineering
- Big Data Processing
- Apache DataFusion
- Rust Programming
- Data Aggregation 
