FROM debian:trixie-slim

RUN apt-get update && apt-get install -y \
    aptly \
    gnupg \
    && rm -rf /var/lib/apt/lists/*

COPY aptly.conf /etc/aptly.conf
COPY entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

EXPOSE 8080

VOLUME ["/data"]

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]