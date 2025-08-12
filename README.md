## Rust GIS Simple

A simple Geographic Information System (GIS) project written in Rust.  This project loads geographic features from a GeoJSON file and displays their geometry and properties in the console.

## Features

- Load GeoJSON data containing points, lines, or polygons  
- Parse and print geometry and properties of each feature  
- Demonstrates basic handling of GIS data in Rust  

## Project Structure

```
rust-gis-simple/
├── Cargo.toml
├── src/
│   └── main.rs
└── data/
    └── points.geojson
```

## Getting Started

### Prerequisites

- Rust (install from [https://rustup.rs/](https://rustup.rs/))

### Installation

1. Clone the repository or download the source code  
2. Navigate into the project directory  

### Running the project

Run the following command in your terminal:

```bash
cargo run
```

You should see the GeoJSON features printed out like this:

```
Loaded 2 features
Geometry: Point([90.4125, 23.8103])
Properties: {"name": String("Dhaka")}
---------------------
Geometry: Point([88.3639, 22.5726])
Properties: {"name": String("Kolkata")}
---------------------
``` 


© mdkhademali