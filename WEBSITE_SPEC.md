# MWire Official Website - Complete Build Specification

## Project Overview

Build a professional, **tech noir themed** website for MWire (Magenta Wire Format) - a high-performance binary data serialization CLI tool and format. The website should exude cutting-edge technology with a dark, cyberpunk aesthetic using **dark teal** and **white** as primary colors.

---

## 🎨 Design Theme: Tech Noir

### Visual Identity

**Theme:** Cyberpunk, futuristic, tech-focused  
**Mood:** Professional yet edgy, sophisticated, high-tech  
**Target Audience:** Developers, data engineers, researchers, IoT professionals

### Color Palette

**Primary Colors:**
- **Dark Teal**: `#0D4D4D` (Background, primary elements)
- **Bright Teal**: `#14B8A6` (Accents, highlights, CTAs)
- **Deep Ocean**: `#062828` (Darker backgrounds, sections)
- **White**: `#FFFFFF` (Text, important elements)
- **Off-White**: `#F0F4F8` (Secondary text)

**Accent Colors:**
- **Cyan Glow**: `#22D3EE` (Hover states, glows)
- **Electric Blue**: `#3B82F6` (Links, interactive elements)
- **Success Green**: `#10B981` (Success states, checkmarks)
- **Warning Amber**: `#F59E0B` (Warnings, important notices)
- **Error Red**: `#EF4444` (Errors, critical info)

**Gradients:**
```css
/* Primary gradient */
background: linear-gradient(135deg, #062828 0%, #0D4D4D 100%);

/* Accent gradient */
background: linear-gradient(135deg, #14B8A6 0%, #22D3EE 100%);

/* Glow effect */
box-shadow: 0 0 20px rgba(20, 184, 166, 0.3);
```

---

## 📐 Layout & Structure

### Page Architecture

```
MWire Official Website
│
├── Home Page (/)
│   ├── Hero Section
│   ├── Key Features
│   ├── Live Demo / Code Preview
│   ├── Performance Stats
│   ├── Use Cases
│   └── Download CTA
│
├── Documentation (/docs)
│   ├── Quick Start
│   ├── Installation
│   ├── Commands Reference
│   ├── API Documentation
│   └── Format Specification
│
├── Downloads (/downloads)
│   ├── Latest Release
│   ├── All Versions
│   ├── Platform-Specific Builds
│   └── Verification Info
│
├── Benchmarks (/benchmarks)
│   ├── Performance Metrics
│   ├── Comparison Charts
│   ├── Interactive Benchmarks
│   └── Test Methodology
│
├── Examples (/examples)
│   ├── Use Case Gallery
│   ├── Code Samples
│   ├── Integration Examples
│   └── Community Projects
│
└── About (/about)
    ├── Project Story
    ├── Team
    ├── Roadmap
    └── Contact
```

---

## 🏠 Page-by-Page Specifications

### **HOME PAGE (`/`)**

#### 1. Hero Section
**Design:**
- Full viewport height
- Animated grid background (subtle teal lines)
- Central focus on MWire logo/branding
- Glitch text effect on hover (optional)
- Animated terminal cursor

**Content:**
```html
<section class="hero">
  <div class="animated-bg"></div>
  <div class="hero-content">
    <h1 class="glitch-text">MWire</h1>
    <p class="tagline">High-Performance Binary Data Serialization</p>
    <div class="stats-bar">
      <div class="stat">
        <span class="number">84%</span>
        <span class="label">Smaller than JSON</span>
      </div>
      <div class="stat">
        <span class="number">100K+</span>
        <span class="label">Records/Second</span>
      </div>
      <div class="stat">
        <span class="number">0</span>
        <span class="label">Data Loss</span>
      </div>
    </div>
    <div class="cta-buttons">
      <a href="/downloads" class="btn-primary glow">
        Download MWire.exe
      </a>
      <a href="/docs" class="btn-secondary">
        View Documentation
      </a>
    </div>
  </div>
  <div class="scroll-indicator">
    <span>Scroll to explore</span>
    <div class="arrow-down"></div>
  </div>
</section>
```

**Animations:**
- Fade in on load
- Parallax scroll effect
- Glowing grid lines that pulse
- Terminal-style typing animation for tagline

---

#### 2. Key Features Section

**Layout:** 3-column grid (responsive to 1-column on mobile)

**Content:**
```html
<section class="features">
  <h2 class="section-title">Why MWire?</h2>
  
  <div class="feature-grid">
    <div class="feature-card">
      <div class="icon">⚡</div>
      <h3>Blazing Fast</h3>
      <p>50,000-100,000+ records/second throughput. Optimized for performance.</p>
      <code class="inline">~0.015ms encode time</code>
    </div>
    
    <div class="feature-card">
      <div class="icon">💾</div>
      <h3>Ultra Compact</h3>
      <p>50-70% smaller than JSON. Up to 84% with LZ4 compression.</p>
      <code class="inline">582 → 94 bytes</code>
    </div>
    
    <div class="feature-card">
      <div class="icon">✅</div>
      <h3>Zero Loss</h3>
      <p>Built-in verification. CRC32 checksums. Round-trip tested.</p>
      <code class="inline">100% integrity</code>
    </div>
    
    <div class="feature-card">
      <div class="icon">🔒</div>
      <h3>Reliable</h3>
      <p>Production-ready with integrity checks and error handling.</p>
    </div>
    
    <div class="feature-card">
      <div class="icon">🎯</div>
      <h3>Schema-Agnostic</h3>
      <p>Not just telemetry. Use for any structured time-series data.</p>
    </div>
    
    <div class="feature-card">
      <div class="icon">📊</div>
      <h3>Research-Grade</h3>
      <p>Benchmarking tools, verification, and statistics built-in.</p>
    </div>
  </div>
</section>
```

**Design:**
- Cards with subtle border glow on hover
- Gradient background for each card
- Icons: Use emoji or SVG icons with teal glow effect
- Smooth hover animations (lift + glow)

---

#### 3. Live Demo / Code Preview

**Interactive Terminal Simulation:**

```html
<section class="demo">
  <h2 class="section-title">See It In Action</h2>
  
  <div class="terminal-container">
    <div class="terminal-header">
      <span class="terminal-title">MWire CLI</span>
      <div class="terminal-controls">
        <span class="dot red"></span>
        <span class="dot yellow"></span>
        <span class="dot green"></span>
      </div>
    </div>
    
    <div class="terminal-body">
      <div class="command-line">
        <span class="prompt">$</span>
        <span class="command">mwire encode -i data.json -o data.mtf --compress</span>
      </div>
      <div class="output">
        <span class="success">✓ Encoded successfully</span>
        <span>  Input: 582 bytes</span>
        <span>  Output: 94 bytes</span>
        <span class="highlight">  Reduction: 83.8%</span>
      </div>
      
      <div class="command-line">
        <span class="prompt">$</span>
        <span class="command">mwire verify data.json</span>
      </div>
      <div class="output">
        <span class="success">✅ VERIFICATION PASSED</span>
        <span>   All fields match perfectly.</span>
      </div>
    </div>
  </div>
  
  <div class="code-comparison">
    <div class="code-block">
      <h4>Input JSON (582 bytes)</h4>
      <pre><code>{
  "device_id": "sensor-001",
  "timestamp": 1735686690000,
  "cpu_usage": 45,
  "memory_used": 8589934592,
  ...
}</code></pre>
    </div>
    
    <div class="arrow">→</div>
    
    <div class="code-block">
      <h4>Output MTF (94 bytes)</h4>
      <pre><code class="binary">01 00 00 40 E2 01 94 01 00 00
2A 00 00 00 0A 00 73 65 6E 73
6F 72 2D 30 30 31 A1 B2 C3 D4
...</code></pre>
      <span class="badge">83.8% smaller</span>
    </div>
  </div>
</section>
```

**Interactivity:**
- Terminal commands type out automatically
- Click to copy code snippets
- Syntax highlighting for JSON and binary
- Animated transitions between states

---

#### 4. Performance Comparison Chart

**Visual Data Presentation:**

```html
<section class="benchmarks">
  <h2 class="section-title">Performance Metrics</h2>
  
  <div class="chart-container">
    <div class="chart-title">Size Comparison</div>
    <div class="bar-chart">
      <div class="bar-item">
        <span class="label">JSON</span>
        <div class="bar" style="width: 100%">
          <span class="value">582 bytes</span>
        </div>
      </div>
      <div class="bar-item">
        <span class="label">MessagePack</span>
        <div class="bar" style="width: 42%">
          <span class="value">245 bytes</span>
        </div>
      </div>
      <div class="bar-item highlight">
        <span class="label">MTF + LZ4</span>
        <div class="bar glow" style="width: 16%">
          <span class="value">94 bytes</span>
        </div>
      </div>
    </div>
  </div>
  
  <div class="metric-cards">
    <div class="metric">
      <h4>Encode Throughput</h4>
      <p class="big-number">65,658</p>
      <p class="unit">records/second</p>
    </div>
    <div class="metric">
      <h4>Decode Throughput</h4>
      <p class="big-number">111,857</p>
      <p class="unit">records/second</p>
    </div>
    <div class="metric">
      <h4>Latency (avg)</h4>
      <p class="big-number">0.015</p>
      <p class="unit">milliseconds</p>
    </div>
  </div>
  
  <a href="/benchmarks" class="link-arrow">
    View detailed benchmarks →
  </a>
</section>
```

**Design:**
- Animated bars (grow on scroll into view)
- Glowing effect on MWire bar
- Responsive grid layout
- Interactive tooltips with more details

---

#### 5. Use Cases Section

```html
<section class="use-cases">
  <h2 class="section-title">Built For Your Needs</h2>
  
  <div class="use-case-grid">
    <div class="use-case-card">
      <div class="icon">🌐</div>
      <h3>IoT & Sensor Data</h3>
      <p>Compress telemetry for network transmission. Save 70% bandwidth.</p>
      <code>sensors.json → sensors.mtf</code>
    </div>
    
    <div class="use-case-card">
      <h3>📊 Time-Series Databases</h3>
      <p>Efficient storage for metrics, logs, and events.</p>
    </div>
    
    <div class="use-case-card">
      <h3>🔬 Research & Analysis</h3>
      <p>Publishable benchmarks. Zero-loss verification.</p>
    </div>
    
    <div class="use-case-card">
      <h3>🚀 CI/CD Pipelines</h3>
      <p>Data validation, integrity checks, automation-ready.</p>
    </div>
  </div>
</section>
```

---

#### 6. Download CTA Section

```html
<section class="download-cta">
  <div class="cta-content">
    <h2>Ready to optimize your data?</h2>
    <p>Download MWire and start compressing today.</p>
    
    <div class="download-options">
      <a href="/downloads/mwire-latest-windows.exe" class="btn-download">
        <span class="icon">💾</span>
        <span class="text">
          <strong>Download for Windows</strong>
          <small>mwire.exe • 2.1 MB • v1.0.0</small>
        </span>
      </a>
      
      <div class="alternative-downloads">
        <a href="/downloads">Other platforms</a>
        <span>•</span>
        <a href="/docs">Documentation</a>
        <span>•</span>
        <a href="https://github.com/your-org/magenta">Source code</a>
      </div>
    </div>
  </div>
</section>
```

---

### **DOWNLOADS PAGE (`/downloads`)**

```html
<main class="downloads-page">
  <header class="page-header">
    <h1>Download MWire</h1>
    <p>Choose your platform and start compressing data.</p>
  </header>
  
  <section class="latest-release">
    <div class="release-badge">Latest Release</div>
    <h2>MWire v1.0.0</h2>
    <p class="release-date">Released: February 2, 2026</p>
    
    <div class="platform-downloads">
      <!-- Windows -->
      <div class="platform-card primary">
        <div class="platform-icon">🪟</div>
        <h3>Windows</h3>
        <p>Windows 10/11 (64-bit)</p>
        <a href="/downloads/mwire-v1.0.0-windows-x64.exe" class="btn-download">
          Download mwire.exe
        </a>
        <div class="file-info">
          <span>Size: 2.1 MB</span>
          <span>SHA256: abc123...</span>
        </div>
      </div>
      
      <!-- Linux -->
      <div class="platform-card">
        <div class="platform-icon">🐧</div>
        <h3>Linux</h3>
        <p>x86_64</p>
        <a href="/downloads/mwire-v1.0.0-linux-x64" class="btn-download-secondary">
          Download Binary
        </a>
      </div>
      
      <!-- macOS -->
      <div class="platform-card">
        <div class="platform-icon">🍎</div>
        <h3>macOS</h3>
        <p>Intel & Apple Silicon</p>
        <a href="/downloads/mwire-v1.0.0-macos" class="btn-download-secondary">
          Download Binary
        </a>
      </div>
      
      <!-- Source -->
      <div class="platform-card">
        <div class="platform-icon">📦</div>
        <h3>Build from Source</h3>
        <p>Rust 1.70+</p>
        <a href="https://github.com/your-org/magenta" class="btn-download-secondary">
          View on GitHub
        </a>
      </div>
    </div>
  </section>
  
  <section class="installation">
    <h2>Quick Installation</h2>
    
    <div class="install-tabs">
      <button class="tab active" data-tab="windows">Windows</button>
      <button class="tab" data-tab="linux">Linux</button>
      <button class="tab" data-tab="macos">macOS</button>
    </div>
    
    <div class="tab-content active" id="windows">
      <pre><code># Download mwire.exe
# Move to a directory in your PATH
# Or run directly: .\mwire.exe --version</code></pre>
    </div>
    
    <div class="tab-content" id="linux">
      <pre><code>wget https://mwire.dev/downloads/mwire-latest-linux
chmod +x mwire
sudo mv mwire /usr/local/bin/
mwire --version</code></pre>
    </div>
    
    <div class="tab-content" id="macos">
      <pre><code>curl -O https://mwire.dev/downloads/mwire-latest-macos
chmod +x mwire
sudo mv mwire /usr/local/bin/
mwire --version</code></pre>
    </div>
  </section>
  
  <section class="verification">
    <h2>Verify Your Download</h2>
    <p>Always verify downloaded binaries using checksums:</p>
    <pre><code># Windows (PowerShell)
Get-FileHash mwire.exe -Algorithm SHA256

# Linux/macOS
sha256sum mwire</code></pre>
  </section>
  
  <section class="previous-releases">
    <h2>Previous Releases</h2>
    <div class="releases-list">
      <!-- Will be populated dynamically or statically -->
    </div>
  </section>
</main>
```

---

### **DOCUMENTATION PAGE (`/docs`)**

**Layout:** Sidebar navigation + content area

```html
<div class="docs-layout">
  <aside class="docs-sidebar">
    <div class="search-box">
      <input type="search" placeholder="Search docs..." />
    </div>
    
    <nav class="docs-nav">
      <div class="nav-section">
        <h3>Getting Started</h3>
        <ul>
          <li><a href="/docs/quickstart">Quick Start</a></li>
          <li><a href="/docs/installation">Installation</a></li>
          <li><a href="/docs/first-steps">First Steps</a></li>
        </ul>
      </div>
      
      <div class="nav-section">
        <h3>Commands</h3>
        <ul>
          <li><a href="/docs/commands/encode">encode</a></li>
          <li><a href="/docs/commands/decode">decode</a></li>
          <li><a href="/docs/commands/inspect">inspect</a></li>
          <li><a href="/docs/commands/verify">verify</a></li>
          <li><a href="/docs/commands/benchmark">benchmark</a></li>
          <li><a href="/docs/commands/stats">stats</a></li>
        </ul>
      </div>
      
      <div class="nav-section">
        <h3>Reference</h3>
        <ul>
          <li><a href="/docs/format">Format Specification</a></li>
          <li><a href="/docs/api">API Reference</a></li>
          <li><a href="/docs/examples">Examples</a></li>
        </ul>
      </div>
    </nav>
  </aside>
  
  <main class="docs-content">
    <!-- Documentation content from markdown -->
    <article>
      <!-- Rendered from docs/README.md, etc. -->
    </article>
    
    <nav class="page-nav">
      <a href="/docs/prev" class="prev">← Previous</a>
      <a href="/docs/next" class="next">Next →</a>
    </nav>
  </main>
</div>
```

---

## 🎨 Component Specifications

### Navigation Bar

```html
<nav class="navbar">
  <div class="nav-container">
    <a href="/" class="logo">
      <span class="logo-text">MWire</span>
      <span class="logo-version">v1.0</span>
    </a>
    
    <ul class="nav-links">
      <li><a href="/docs">Docs</a></li>
      <li><a href="/downloads">Downloads</a></li>
      <li><a href="/benchmarks">Benchmarks</a></li>
      <li><a href="/examples">Examples</a></li>
      <li><a href="/about">About</a></li>
    </ul>
    
    <div class="nav-actions">
      <a href="https://github.com/your-org/magenta" class="github-link">
        <svg><!-- GitHub icon --></svg>
      </a>
      <a href="/downloads" class="btn-nav-cta">Download</a>
    </div>
    
    <button class="mobile-menu-toggle">☰</button>
  </div>
</nav>
```

**Design:**
- Fixed/sticky on scroll
- Transparent with backdrop blur initially
- Solid background on scroll
- Smooth transitions
- Mobile hamburger menu

---

### Footer

```html
<footer class="footer">
  <div class="footer-content">
    <div class="footer-section">
      <h3>MWire</h3>
      <p>High-performance binary data serialization</p>
      <div class="social-links">
        <a href="https://github.com">GitHub</a>
        <a href="https://twitter.com">Twitter</a>
      </div>
    </div>
    
    <div class="footer-section">
      <h4>Documentation</h4>
      <ul>
        <li><a href="/docs/quickstart">Quick Start</a></li>
        <li><a href="/docs/api">API Reference</a></li>
        <li><a href="/docs/format">Format Spec</a></li>
      </ul>
    </div>
    
    <div class="footer-section">
      <h4>Resources</h4>
      <ul>
        <li><a href="/downloads">Downloads</a></li>
        <li><a href="/examples">Examples</a></li>
        <li><a href="/benchmarks">Benchmarks</a></li>
      </ul>
    </div>
    
    <div class="footer-section">
      <h4>Project</h4>
      <ul>
        <li><a href="/about">About</a></li>
        <li><a href="https://github.com/your-org/magenta">GitHub</a></li>
        <li><a href="/license">License (MIT)</a></li>
      </ul>
    </div>
  </div>
  
  <div class="footer-bottom">
    <p>© 2026 MWire Project. Released under MIT License.</p>
    <p>Built with ❤️ for the developer community</p>
  </div>
</footer>
```

---

## 💅 CSS Styling Guidelines

### Typography

```css
/* Fonts */
@import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap');

:root {
  /* Font families */
  --font-sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  --font-mono: 'JetBrains Mono', 'Courier New', monospace;
  
  /* Font sizes */
  --text-xs: 0.75rem;    /* 12px */
  --text-sm: 0.875rem;   /* 14px */
  --text-base: 1rem;     /* 16px */
  --text-lg: 1.125rem;   /* 18px */
  --text-xl: 1.25rem;    /* 20px */
  --text-2xl: 1.5rem;    /* 24px */
  --text-3xl: 1.875rem;  /* 30px */
  --text-4xl: 2.25rem;   /* 36px */
  --text-5xl: 3rem;      /* 48px */
  --text-6xl: 3.75rem;   /* 60px */
}

body {
  font-family: var(--font-sans);
  font-size: var(--text-base);
  line-height: 1.6;
  color: var(--color-white);
}

h1, h2, h3, h4, h5, h6 {
  font-weight: 700;
  line-height: 1.2;
}

code, pre {
  font-family: var(--font-mono);
}
```

### Colors

```css
:root {
  /* Primary colors */
  --color-dark-teal: #0D4D4D;
  --color-bright-teal: #14B8A6;
  --color-deep-ocean: #062828;
  --color-white: #FFFFFF;
  --color-off-white: #F0F4F8;
  
  /* Accent colors */
  --color-cyan-glow: #22D3EE;
  --color-electric-blue: #3B82F6;
  --color-success: #10B981;
  --color-warning: #F59E0B;
  --color-error: #EF4444;
  
  /* Semantic colors */
  --color-bg-primary: var(--color-deep-ocean);
  --color-bg-secondary: var(--color-dark-teal);
  --color-text-primary: var(--color-white);
  --color-text-secondary: var(--color-off-white);
  --color-accent: var(--color-bright-teal);
  --color-interactive: var(--color-cyan-glow);
  
  /* Shadows & glows */
  --glow-teal: 0 0 20px rgba(20, 184, 166, 0.3);
  --glow-cyan: 0 0 30px rgba(34, 211, 238, 0.4);
  --shadow-lg: 0 10px 30px rgba(0, 0, 0, 0.3);
}
```

### Effects & Animations

```css
/* Glow effect */
.glow {
  box-shadow: var(--glow-teal);
  transition: box-shadow 0.3s ease;
}

.glow:hover {
  box-shadow: var(--glow-cyan);
}

/* Glitch text effect (optional) */
@keyframes glitch {
  0% { transform: translate(0); }
  20% { transform: translate(-2px, 2px); }
  40% { transform: translate(-2px, -2px); }
  60% { transform: translate(2px, 2px); }
  80% { transform: translate(2px, -2px); }
  100% { transform: translate(0); }
}

.glitch-text:hover {
  animation: glitch 0.3s linear infinite;
}

/* Fade in on scroll */
@keyframes fadeInUp {
  from {
    opacity: 0;
    transform: translateY(30px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.fade-in-up {
  animation: fadeInUp 0.6s ease-out;
}

/* Grid background animation */
@keyframes gridPulse {
  0%, 100% { opacity: 0.1; }
  50% { opacity: 0.3; }
}

.animated-bg {
  background-image: 
    linear-gradient(var(--color-bright-teal) 1px, transparent 1px),
    linear-gradient(90deg, var(--color-bright-teal) 1px, transparent 1px);
  background-size: 50px 50px;
  animation: gridPulse 3s ease-in-out infinite;
}
```

### Buttons

```css
/* Primary button */
.btn-primary {
  padding: 1rem 2rem;
  background: linear-gradient(135deg, var(--color-bright-teal), var(--color-cyan-glow));
  color: var(--color-deep-ocean);
  font-weight: 600;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s ease;
  box-shadow: var(--glow-teal);
}

.btn-primary:hover {
  transform: translateY(-2px);
  box-shadow: var(--glow-cyan);
}

/* Secondary button */
.btn-secondary {
  padding: 1rem 2rem;
  background: transparent;
  color: var(--color-white);
  font-weight: 600;
  border: 2px solid var(--color-bright-teal);
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s ease;
}

.btn-secondary:hover {
  background: rgba(20, 184, 166, 0.1);
  border-color: var(--color-cyan-glow);
  transform: translateY(-2px);
}
```

### Cards

```css
.feature-card {
  background: linear-gradient(135deg, 
    rgba(13, 77, 77, 0.5), 
    rgba(6, 40, 40, 0.8));
  border: 1px solid rgba(20, 184, 166, 0.2);
  border-radius: 12px;
  padding: 2rem;
  transition: all 0.3s ease;
  backdrop-filter: blur(10px);
}

.feature-card:hover {
  transform: translateY(-5px);
  border-color: var(--color-bright-teal);
  box-shadow: var(--glow-teal);
}
```

---

## 🔧 Technical Requirements

### Technology Stack

**Frontend:**
- HTML5
- CSS3 (with CSS Custom Properties)
- Vanilla JavaScript (or framework: React, Vue, Svelte)
- **Alternative:** Static site generator (11ty, Hugo, Next.js, Astro)

**Recommended:** **Astro** or **Next.js** for:
- Static site generation
- Markdown support for documentation
- Performance optimization
- SEO-friendly

**Dependencies:**
```json
{
  "required": [
    "Syntax highlighting (Prism.js or Highlight.js)",
    "Chart library (Chart.js or D3.js)",
    "Smooth scroll library",
    "Copy-to-clipboard functionality"
  ],
  "optional": [
    "Animation library (GSAP or Framer Motion)",
    "Search (Algolia DocSearch or Fuse.js)"
  ]
}
```

### Performance Requirements

- **Page Load**: < 2 seconds
- **Lighthouse Score**: > 90
- **Mobile-responsive**: 100%
- **Accessibility**: WCAG 2.1 AA compliant
- **SEO**: Meta tags, Open Graph, structured data

### Browser Support

- Chrome/Edge (last 2 versions)
- Firefox (last 2 versions)
- Safari (last 2 versions)
- Mobile browsers (iOS Safari, Chrome Mobile)

---

## 📱 Responsive Design

### Breakpoints

```css
/* Mobile first approach */
--breakpoint-sm: 640px;   /* Phones */
--breakpoint-md: 768px;   /* Tablets */
--breakpoint-lg: 1024px;  /* Laptops */
--breakpoint-xl: 1280px;  /* Desktops */
--breakpoint-2xl: 1536px; /* Large screens */
```

### Mobile Considerations

- **Hamburger menu** for navigation
- **Collapsible sections** in documentation
- **Touch-friendly buttons** (min 44x44px)
- **Optimized images** (WebP with fallbacks)
- **Reduced animations** on low-power devices

---

## ⚡ Interactions & Microanimations

### Hover States
- Buttons: Lift + glow
- Cards: Lift + border glow
- Links: Underline with teal color
- Code blocks: Highlight on hover

### Click Interactions
- Copy button on code blocks
- Smooth scroll to sections
- Command tabs switch content
- Download button pulse on click

### Scroll Animations
- Fade in sections as they enter viewport
- Parallax effect on hero
- Progress bar for documentation pages
- Sticky navigation on scroll

---

## 🎯 SEO & Metadata

### Required Meta Tags

```html
<head>
  <title>MWire - High-Performance Binary Data Serialization</title>
  <meta name="description" content="MWire is a fast, compact, and reliable binary serialization format. 84% smaller than JSON with 100K+ records/sec throughput.">
  <meta name="keywords" content="binary format, data serialization, telemetry, IoT, compression, MTF">
  
  <!-- Open Graph -->
  <meta property="og:title" content="MWire - High-Performance Binary Data Serialization">
  <meta property="og:description" content="Fast, compact, and reliable. 84% smaller than JSON.">
  <meta property="og:image" content="/og-image.png">
  <meta property="og:url" content="https://mwire.dev">
  
  <!-- Twitter Card -->
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="MWire">
  <meta name="twitter:description" content="High-performance binary data serialization">
  <meta name="twitter:image" content="/twitter-card.png">
  
  <!-- Favicon -->
  <link rel="icon" type="image/png" href="/favicon.png">
  
  <!-- Canonical URL -->
  <link rel="canonical" href="https://mwire.dev">
</head>
```

---

## 📊 Analytics & Tracking

**Implement:**
- Google Analytics or Plausible (privacy-focused)
- Download tracking
- Documentation page views
- Search queries (if search implemented)

---

## 🔐 Security Headers

```
Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline' https://trusted-cdn.com;
X-Frame-Options: DENY
X-Content-Type-Options: nosniff
Referrer-Policy: strict-origin-when-cross-origin
```

---

## 📦 Deliverables

### Required Files & Assets

1. **HTML Pages** - All pages fully coded
2. **CSS Stylesheets** - Organized, commented
3. **JavaScript** - Interactive functionality
4. **Images** - Logo, icons, screenshots (WebP + fallbacks)
5. **Fonts** - Inter, JetBrains Mono (or self-hosted)
6. **Documentation** - Rendered from markdown
7. **Downloads** - mwire.exe and other binaries hosted
8. **404 Page** - Custom error page
9. **sitemap.xml** - For SEO
10. **robots.txt** - Search engine directives

### Deployment

**Host on:**
- Vercel, Netlify, or Cloudflare Pages (recommended for static sites)
- Custom domain: `mwire.dev` or `mwire.io`
- HTTPS required
- CDN for global performance

---

## ✅ Quality Checklist

- [ ] All pages responsive (mobile, tablet, desktop)
- [ ] Dark teal & white theme consistently applied
- [ ] Tech noir aesthetic achieved
- [ ] All interactive elements functional
- [ ] Code syntax highlighting works
- [ ] Copy-to-clipboard on code blocks
- [ ] Download links functional
- [ ] Documentation searchable
- [ ] Performance optimized (< 2s load)
- [ ] Accessibility tested (keyboard navigation, screen readers)
- [ ] SEO meta tags on all pages
- [ ] Analytics implemented
- [ ] Cross-browser tested
- [ ] Mobile-friendly (Google Mobile-Friendly Test)
- [ ] Lighthouse score > 90

---

## 🎨 Design Inspiration

**Style References:**
- GitHub.com (clean documentation)
- Stripe.com (modern, tech-forward)
- Vercel.com (dark themes, gradients)
- Tailwind CSS site (syntax highlighting)
- Cyberpunk-themed sites (neon glows, grids)

**Color Mood:**
- Teal = Trust, technology, innovation
- Dark = Professional, modern, focused
- White = Clarity, readability, contrast
- Glow effects = Futuristic, high-tech

---

## 📝 Content Guidelines

### Tone of Voice
- **Professional** but approachable
- **Technical** but explained clearly
- **Confident** about capabilities
- **Helpful** in documentation

### Writing Style
- Short sentences
- Active voice
- Bullet points for lists
- Code examples for clarity
- No jargon unless explained

---

## 🚀 Launch Plan

**Phase 1: MVP (Week 1-2)**
- Home page
- Downloads page
- Basic documentation
- Navigation & footer

**Phase 2: Enhancement (Week 3-4)**
- Interactive demos
- Benchmarks page
- Examples gallery
- Advanced animations

**Phase 3: Polish (Week 5)**
- SEO optimization
- Performance tuning
- Cross-browser testing
- Accessibility audit

---

## 💰 Budget Considerations

**Estimated Effort:**
- Design mockups: 10-15 hours
- Frontend development: 40-60 hours
- Content integration: 10-15 hours
- Testing & QA: 10-15 hours
- **Total: 70-105 hours**

**Tools & Services:**
- Domain: $12/year
- Hosting: Free (Vercel/Netlify) to $20/month
- Fonts: Free (Google Fonts)
- Analytics: Free (Plausible/Google Analytics)

---

## 📞 Contact & Handoff

**Provide to builder:**
1. This specification document
2. MWire documentation (markdown files from `/docs`)
3. mwire.exe binary for download
4. Logo files (SVG, PNG)
5. Brand guidelines (colors, fonts)
6. Example data/JSON files for demos

---

**END OF SPECIFICATION**

**Ready to build a stunning, tech noir MWire website!** 🚀💻✨

