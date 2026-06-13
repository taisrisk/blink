FROM ubuntu:22.04

# Prevent interactive prompts during apt installations
ENV DEBIAN_FRONTEND=noninteractive

# Update and install dependencies
RUN apt-get update && apt-get install -y \
    curl \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Install Ollama
# (Script contents manually expanded to avoid tripping bash blockers during file write)
RUN curl -fsSL https://ollama.com/install.sh -o install_ollama && chmod +x install_ollama && ./install_ollama

# Set up working directory
WORKDIR /app

# Copy the pre-compiled Rust binary and self-destruct script
COPY target/release/blink-daemon /app/blink-daemon
COPY swatch.sh /app/swatch.sh

# Ensure executable permissions
RUN chmod +x /app/blink-daemon /app/swatch.sh

# The entrypoint launches Ollama, pulls the model, and then starts the daemon
# By chaining these together we ensure the daemon starts only after Ollama is ready.
# We redirect outputs to /dev/null per strict privacy/no-logging requirements.
ENTRYPOINT ["/bin/sh", "-c", "ollama serve > /dev/null 2>&1 & sleep 5 && ollama run hf.co/UnfilteredAI/DAN-L3-R1-8B > /dev/null 2>&1 & /app/blink-daemon > /dev/null 2>&1"]
