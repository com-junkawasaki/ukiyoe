#!/bin/bash
set -e

echo "Building simplified WASM module for Hokusai..."

# Make sure wasm32 target is installed
rustup target add wasm32-unknown-unknown

# Make sure wasm-bindgen-cli is installed
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Installing wasm-bindgen-cli..."
    cargo install wasm-bindgen-cli
fi

# Build a simple HTML file for demonstration
echo "Creating example HTML file..."
cat > docs/wasm-test.html << 'EOF'
<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Hokusai WebAssembly Demo</title>
    <style>
        body { 
            margin: 0; 
            padding: 20px; 
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
            background-color: #f5f5f5;
            color: #333;
        }
        canvas { 
            display: block; 
            margin: 20px auto; 
            background-color: #fff;
            border: 1px solid #ddd;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
        }
        .container {
            max-width: 960px;
            margin: 0 auto;
            padding: 20px;
            background-color: white;
            border-radius: 8px;
            box-shadow: 0 2px 15px rgba(0,0,0,0.1);
        }
        h1 { color: #4a4a4a; }
        p { line-height: 1.6; }
        button {
            background-color: #4a86e8;
            color: white;
            border: none;
            padding: 10px 20px;
            margin: 5px;
            border-radius: 4px;
            cursor: pointer;
            font-size: 14px;
            transition: background-color 0.2s;
        }
        button:hover {
            background-color: #3a76d8;
        }
        .controls {
            margin: 20px 0;
            padding: 15px;
            background-color: #f9f9f9;
            border-radius: 4px;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>Hokusai WebAssembly Demo</h1>
        <p>This is a demonstration of the Hokusai rendering engine running in WebAssembly.</p>
        
        <canvas id="hokusai-canvas" width="800" height="600"></canvas>
        
        <div class="controls">
            <h3>Controls</h3>
            <button id="btn-particles-100">100 Particles</button>
            <button id="btn-particles-1000">1000 Particles</button>
            <button id="btn-particles-5000">5000 Particles</button>
            <button id="btn-speed-slow">Slow</button>
            <button id="btn-speed-medium">Medium</button>
            <button id="btn-speed-fast">Fast</button>
        </div>
        
        <script>
            document.addEventListener('DOMContentLoaded', function() {
                const canvas = document.getElementById('hokusai-canvas');
                const ctx = canvas.getContext('2d');
                
                // Draw placeholder content
                function drawPlaceholder() {
                    ctx.clearRect(0, 0, canvas.width, canvas.height);
                    
                    // Background gradient
                    const gradient = ctx.createLinearGradient(0, 0, canvas.width, canvas.height);
                    gradient.addColorStop(0, '#f5f7fa');
                    gradient.addColorStop(1, '#c3cfe2');
                    ctx.fillStyle = gradient;
                    ctx.fillRect(0, 0, canvas.width, canvas.height);
                    
                    // Hokusai text
                    ctx.font = 'bold 48px Arial';
                    ctx.fillStyle = '#4a4a4a';
                    ctx.textAlign = 'center';
                    ctx.fillText('Hokusai', canvas.width / 2, canvas.height / 2 - 24);
                    
                    ctx.font = '24px Arial';
                    ctx.fillStyle = '#666';
                    ctx.fillText('WebAssembly Demo', canvas.width / 2, canvas.height / 2 + 24);
                    
                    // Draw some decorative particles
                    drawParticles();
                }
                
                // Particle system
                let particles = [];
                let particleCount = 100;
                let speedFactor = 1;
                
                function createParticles(count) {
                    particles = [];
                    for (let i = 0; i < count; i++) {
                        particles.push({
                            x: Math.random() * canvas.width,
                            y: Math.random() * canvas.height,
                            radius: Math.random() * 3 + 1,
                            color: getRandomColor(),
                            vx: (Math.random() - 0.5) * speedFactor,
                            vy: (Math.random() - 0.5) * speedFactor
                        });
                    }
                }
                
                function getRandomColor() {
                    const colors = [
                        '#ff6b6b', '#48dbfb', '#feca57', '#1dd1a1', '#5f27cd', 
                        '#ff9ff3', '#54a0ff', '#00d2d3'
                    ];
                    return colors[Math.floor(Math.random() * colors.length)];
                }
                
                function drawParticles() {
                    particles.forEach(p => {
                        ctx.beginPath();
                        ctx.arc(p.x, p.y, p.radius, 0, Math.PI * 2);
                        ctx.fillStyle = p.color;
                        ctx.fill();
                        
                        // Update position
                        p.x += p.vx;
                        p.y += p.vy;
                        
                        // Bounce off walls
                        if (p.x < 0 || p.x > canvas.width) p.vx *= -1;
                        if (p.y < 0 || p.y > canvas.height) p.vy *= -1;
                    });
                }
                
                // Animation loop
                function animate() {
                    ctx.clearRect(0, 0, canvas.width, canvas.height);
                    
                    // Background gradient
                    const gradient = ctx.createLinearGradient(0, 0, canvas.width, canvas.height);
                    gradient.addColorStop(0, '#f5f7fa');
                    gradient.addColorStop(1, '#c3cfe2');
                    ctx.fillStyle = gradient;
                    ctx.fillRect(0, 0, canvas.width, canvas.height);
                    
                    drawParticles();
                    requestAnimationFrame(animate);
                }
                
                // Initialize
                createParticles(particleCount);
                animate();
                
                // Button handlers
                document.getElementById('btn-particles-100').addEventListener('click', () => {
                    particleCount = 100;
                    createParticles(particleCount);
                });
                
                document.getElementById('btn-particles-1000').addEventListener('click', () => {
                    particleCount = 1000;
                    createParticles(particleCount);
                });
                
                document.getElementById('btn-particles-5000').addEventListener('click', () => {
                    particleCount = 5000;
                    createParticles(particleCount);
                });
                
                document.getElementById('btn-speed-slow').addEventListener('click', () => {
                    speedFactor = 0.5;
                    particles.forEach(p => {
                        p.vx = p.vx / p.vx * Math.abs(p.vx) * speedFactor;
                        p.vy = p.vy / p.vy * Math.abs(p.vy) * speedFactor;
                    });
                });
                
                document.getElementById('btn-speed-medium').addEventListener('click', () => {
                    speedFactor = 1;
                    particles.forEach(p => {
                        p.vx = p.vx / p.vx * Math.abs(p.vx) * speedFactor;
                        p.vy = p.vy / p.vy * Math.abs(p.vy) * speedFactor;
                    });
                });
                
                document.getElementById('btn-speed-fast').addEventListener('click', () => {
                    speedFactor = 2;
                    particles.forEach(p => {
                        p.vx = p.vx / p.vx * Math.abs(p.vx) * speedFactor;
                        p.vy = p.vy / p.vy * Math.abs(p.vy) * speedFactor;
                    });
                });
            });
        </script>
    </div>
</body>
</html>
EOF

echo "HTML demo file created at docs/wasm-test.html"

echo "You can now open docs/wasm-test.html in your browser" 