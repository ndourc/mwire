"""
Python usage example for Magenta Telemetry Format

Install first:
    pip install magenta-telemetry

Or build from source:
    cd python
    maturin develop
"""

import magenta_telemetry as mtf

def main():
    print("Magenta Telemetry Format - Python Example\n")

    # 1. Create telemetry data
    telemetry = mtf.TelemetryData(
        device_id="magenta-device-001",
        uuid="a1b2c3d4-e5f6-0718-293a-4b5c6d7e8f90",
        timestamp=1735686690000,
        sequence_number=1,
    )
    
    # Set metrics
    telemetry.cpu_usage_percent = 75
    telemetry.cpu_temperature = 65.5
    telemetry.memory_total = 17179869184  # 16 GB
    telemetry.memory_used = 8589934592    # 8 GB
    telemetry.memory_available = 8589934592

    print("📊 Created telemetry:")
    print(f"  Device: {telemetry.device_id}")
    print(f"  CPU: {telemetry.cpu_usage_percent}%")
    print(f"  Memory: {telemetry.memory_used // (1024**3)} GB used")
    print()

    # 2. Encode to binary (with LZ4 compression)
    encoded = mtf.encode(telemetry, compression="lz4")
    print(f"Encoded to {len(encoded)} bytes")
    print(f"  Compression: LZ4")
    print()

    # 3. Decode from binary
    decoded = mtf.decode(encoded)
    print("Decoded successfully:")
    print(f"  Device: {decoded.device_id}")
    print(f"  CPU: {decoded.cpu_usage_percent}%")
    print()

    # 4. Delta encoding example
    snapshot1 = mtf.sample()  # Get sample data
    snapshot2 = mtf.sample()
    
    # Simulate changes
    snapshot2.cpu_usage_percent = 85
    snapshot2.memory_used = 9663676416  # 9 GB
    snapshot2.sequence_number = snapshot1.sequence_number + 1
    snapshot2.timestamp = snapshot1.timestamp + 1000

    delta = mtf.compute_delta(snapshot1, snapshot2)
    
    # Encode both
    full_encoded = mtf.encode(snapshot2, compression="lz4")
    delta_encoded = mtf.encode(delta, compression="lz4")

    print("Δ Delta encoding:")
    print(f"  Full packet: {len(full_encoded)} bytes")
    print(f"  Delta packet: {len(delta_encoded)} bytes")
    reduction = ((len(full_encoded) - len(delta_encoded)) / len(full_encoded)) * 100
    print(f"  Reduction: {reduction:.1f}%")
    print()

    # 5. Apply delta to reconstruct full state
    reconstructed = mtf.apply_delta(snapshot1, delta)
    print("✓ Delta applied successfully")
    print(f"  Reconstructed CPU usage: {reconstructed.cpu_usage_percent}%")
    print()

    print("✓ All operations completed successfully!")


if __name__ == "__main__":
    main()
