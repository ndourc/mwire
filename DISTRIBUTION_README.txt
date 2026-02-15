# MWire Distribution Package

## 📦 Package Contents

This distribution contains the official MWire CLI tool for Windows.

### What's Included

```
mwire-v1.0.0-windows/
├── mwire.exe                  # Main executable (Windows 64-bit)
├── README.txt                 # This file
├── LICENSE.txt                # MIT License
├── QUICKSTART.txt             # Quick start guide
├── CHANGELOG.txt              # Version history
└── examples/
    ├── sample.json            # Example input file
    └── README.txt             # Examples documentation
```

---

## ⚡ Quick Start

### 1. Installation

**Option A: Add to PATH (Recommended)**
1. Copy `mwire.exe` to `C:\Program Files\MWire\`
2. Add `C:\Program Files\MWire\` to your system PATH
3. Open new command prompt/PowerShell
4. Test: `mwire --version`

**Option B: Run Directly**
1. Place `mwire.exe` in your project folder
2. Run: `.\mwire.exe --version`

### 2. Verify Installation

```powershell
# Check version
mwire --version

# View help
mwire --help
```

---

## 🚀 Basic Usage

### Encode JSON to MTF

```powershell
mwire encode -i data.json -o data.mtf
```

### Encode with Compression

```powershell
mwire encode -i data.json -o data.mtf --compress
```

### Decode MTF to JSON

```powershell
mwire decode -i data.mtf -o output.json --pretty
```

### Inspect MTF File

```powershell
mwire inspect dataset.mtf
```

### Verify Data Integrity

```powershell
mwire verify data.json
```

### Performance Benchmark

```powershell
mwire benchmark data.json --iterations 1000
```

### View Statistics

```powershell
mwire stats dataset.mtf
```

---

## 📚 Documentation

**Full documentation available at:**
- Website: https://mwire.dev/docs
- GitHub: https://github.com/your-org/magenta-telemetry-format

**Included files:**
- QUICKSTART.txt - Get started in 5 minutes
- Full docs available online

---

## 🔒 Security

### Verify Download Integrity

**SHA256 Checksum:**
```
[TO BE FILLED WITH ACTUAL CHECKSUM]
```

**Verify using PowerShell:**
```powershell
Get-FileHash mwire.exe -Algorithm SHA256
```

Compare the output with the checksum above.

---

## 📝 System Requirements

- **OS**: Windows 10 or Windows 11 (64-bit)
- **Processor**: Any modern x64 processor
- **RAM**: 50 MB minimum
- **Disk Space**: 5 MB

**No dependencies required** - MWire is a standalone executable.

---

## ⚙️ Available Commands

| Command | Description |
|---------|-------------|
| `encode` | Convert JSON to MTF binary format |
| `decode` | Convert MTF binary to JSON |
| `inspect` | View MTF file contents |
| `verify` | Verify round-trip encode/decode integrity |
| `benchmark` | Measure encoding/decoding performance |
| `stats` | Show statistics for MTF file or dataset |
| `stress-test` | High-volume performance testing |

Use `mwire <command> --help` for detailed command help.

---

## 🐛 Troubleshooting

### "mwire is not recognized..."

**Solution:** Add mwire.exe location to PATH or use full path:
```powershell
C:\path\to\mwire.exe --version
```

### Antivirus False Positive

Some antivirus software may flag new executables. This is a false positive.

**Solution:**
1. Verify SHA256 checksum (see above)
2. Add exception in your antivirus
3. Download from official source only

### Permission Denied

**Solution:** Run as administrator or move to user directory:
```powershell
# Move to user bin
move mwire.exe %USERPROFILE%\bin\
```

---

## 🆘 Support

**Need help?**
- Documentation: https://mwire.dev/docs
- GitHub Issues: https://github.com/your-org/magenta/issues
- Examples: Check the `examples/` folder

---

## 📄 License

MWire is released under the **MIT License**.

```
MIT License

Copyright (c) 2026 MWire Project

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 🔄 Updates

**Current Version:** 1.0.0  
**Release Date:** February 2, 2026

**Check for updates:**
- Website: https://mwire.dev/downloads
- GitHub Releases: https://github.com/your-org/magenta/releases

---

## ✨ What's New in v1.0.0

**Features:**
- ✅ Encode/decode JSON ↔ MTF binary
- ✅ Inspect MTF files with packet range selection
- ✅ Round-trip verification for data integrity
- ✅ Performance benchmarking tools
- ✅ Statistical analysis of datasets
- ✅ LZ4 compression support
- ✅ CRC32 checksum validation

**Performance:**
- 65,000+ records/sec encoding
- 111,000+ records/sec decoding
- 50-70% size reduction vs JSON
- Up to 84% reduction with LZ4 compression

---

## 🌟 Thank You

Thank you for using MWire!

If you find it useful, please:
- ⭐ Star on GitHub
- 📢 Share with colleagues
- 🐛 Report bugs or request features
- 💡 Contribute improvements

**MWire: Fast. Compact. Verified.**

---

**Official Website:** https://mwire.dev  
**Documentation:** https://mwire.dev/docs  
**Source Code:** https://github.com/your-org/magenta-telemetry-format

**Made with ❤️ for the developer community**
