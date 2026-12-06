FROM amazonlinux:2023
RUN dnf install -y systemd python3 iproute kmod procps-ng && dnf clean all
STOPSIGNAL SIGRTMIN+3
CMD ["/usr/sbin/init"]
