use std::{
    fmt::{Debug, Formatter, Result as FmtResult},
    net::IpAddr,
    sync::Arc,
};

use boringtun::{
    noise::{Tunn, TunnResult, errors::WireGuardError},
    x25519::{PublicKey, StaticSecret},
};
use tokio::{
    net::UdpSocket,
    sync::{RwLock, watch},
    time::{Duration, interval},
};
use tracing::{debug, error, warn};
use tun_rs::AsyncDevice;

use crate::{
    error::{ConfigurationError, Result, TunnelError},
    tunnel::status::TunnelMetrics,
};

pub const TUNNEL_MTU: u16 = 1280;

const PACKET_BUFFER_LENGTH: usize = 1500;
const TIMER_INTERVAL: Duration = Duration::from_millis(250);
const KEY_LENGTH: usize = 32;

pub struct Tunnel {
    tun: AsyncDevice,
    udp: UdpSocket,
    wg: Tunn,
    shutdown_rx: watch::Receiver<()>,
    metrics: Arc<RwLock<TunnelMetrics>>,
}

impl Tunnel {
    pub fn new(
        tun: AsyncDevice,
        udp: UdpSocket,
        wg: Tunn,
        shutdown_rx: watch::Receiver<()>,
    ) -> Self {
        Self {
            tun,
            udp,
            wg,
            shutdown_rx,
            metrics: Arc::new(RwLock::new(TunnelMetrics::default())),
        }
    }

    pub fn get_metrics(&self) -> Arc<RwLock<TunnelMetrics>> {
        Arc::clone(&self.metrics)
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut tun_buf = [0_u8; PACKET_BUFFER_LENGTH];
        let mut udp_buf = [0_u8; PACKET_BUFFER_LENGTH];
        let mut out_buf = [0_u8; PACKET_BUFFER_LENGTH];
        let mut timer_interval = interval(TIMER_INTERVAL);
        debug!("starting tunnel");

        loop {
            tokio::select! {
                _ = self.shutdown_rx.changed() => {
                    debug!("shutdown requested");
                    break;
                }
                result = self.tun.recv(&mut tun_buf) => {
                    let received_length = result.map_err(TunnelError::io("read from the TUN device"))?;
                    #[expect(clippy::indexing_slicing, reason = "recv never returns more than the buffer length")]
                    let received_packet = &tun_buf[..received_length];
                    self.forward_outbound_packet(received_packet, &mut out_buf).await;
                }
                Ok((received_length, source_address)) = self.udp.recv_from(&mut udp_buf) => {
                    #[expect(clippy::indexing_slicing, reason = "recv_from never returns more than the buffer length")]
                    let received_packet = &udp_buf[..received_length];
                    self.forward_inbound_packet(source_address.ip(), received_packet, &mut out_buf).await?;
                }
                _ = timer_interval.tick() => {
                    self.handle_timer_tick(&mut out_buf).await;
                }
            }
        }

        debug!("clean shutdown");
        Ok(())
    }

    async fn forward_outbound_packet(&mut self, received_packet: &[u8], out_buf: &mut [u8]) {
        match self.wg.encapsulate(received_packet, out_buf) {
            TunnResult::WriteToNetwork(packet) => match self.udp.send(packet).await {
                Ok(sent) => self.record_sent(sent).await,
                Err(error) => warn!(%error, "UDP send failed"),
            },
            TunnResult::Err(error) => warn!(?error, "encapsulate error"),
            _ => {}
        }
    }

    async fn forward_inbound_packet(
        &mut self,
        source_ip: IpAddr,
        received_packet: &[u8],
        out_buf: &mut [u8],
    ) -> Result<()> {
        self.record_received(received_packet.len()).await;
        match self
            .wg
            .decapsulate(Some(source_ip), received_packet, out_buf)
        {
            TunnResult::WriteToTunnelV4(packet, _) | TunnResult::WriteToTunnelV6(packet, _) => {
                self.tun
                    .send(packet)
                    .await
                    .map_err(TunnelError::io("write to the TUN device"))?;
            }
            TunnResult::WriteToNetwork(packet) => {
                self.udp
                    .send(packet)
                    .await
                    .map_err(TunnelError::io("send over the UDP socket"))?;
                self.flush_queued_packets(out_buf).await?;
            }
            TunnResult::Done => {}
            TunnResult::Err(error) => debug!(?error, "decapsulate error"),
        }
        Ok(())
    }

    async fn flush_queued_packets(&mut self, out_buf: &mut [u8]) -> Result<()> {
        while let TunnResult::WriteToNetwork(queued_packet) =
            self.wg.decapsulate(None, &[], out_buf)
        {
            self.udp
                .send(queued_packet)
                .await
                .map_err(TunnelError::io("send over the UDP socket"))?;
        }
        Ok(())
    }

    async fn handle_timer_tick(&mut self, out_buf: &mut [u8]) {
        match self.wg.update_timers(out_buf) {
            TunnResult::WriteToNetwork(packet) => {
                if let Err(error) = self.udp.send(packet).await {
                    warn!(%error, "UDP send failed during timer update");
                }
            }
            TunnResult::Err(WireGuardError::ConnectionExpired) => {
                warn!("wireGuard session expired, initiating new handshake");
                self.initiate_handshake(out_buf).await;
            }
            TunnResult::Err(error) => error!(?error, "timer update error"),
            _ => {}
        }
    }

    async fn initiate_handshake(&mut self, out_buf: &mut [u8]) {
        match self.wg.format_handshake_initiation(out_buf, true) {
            TunnResult::WriteToNetwork(packet) => {
                if let Err(error) = self.udp.send(packet).await {
                    warn!(%error, "handshake initiation send failed");
                }
            }
            TunnResult::Err(error) => error!(?error, "handshake initiation failed"),
            _ => {}
        }
    }

    async fn record_sent(&self, byte_count: usize) {
        let mut metrics = self.metrics.write().await;
        metrics.bytes_sent += u64::try_from(byte_count).unwrap_or(u64::MAX);
        metrics.packets_sent += 1;
    }

    async fn record_received(&self, byte_count: usize) {
        let mut metrics = self.metrics.write().await;
        metrics.bytes_received += u64::try_from(byte_count).unwrap_or(u64::MAX);
        metrics.packets_received += 1;
    }
}

impl Debug for Tunnel {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.debug_struct("Tunnel").finish_non_exhaustive()
    }
}

pub fn create_wireguard_tunnel(private_key: &[u8], public_key: &[u8]) -> Result<Tunn> {
    let private_key_bytes = parse_key_bytes(private_key, "private_key")?;
    let public_key_bytes = parse_key_bytes(public_key, "public_key")?;

    Ok(Tunn::new(
        StaticSecret::from(private_key_bytes),
        PublicKey::from(public_key_bytes),
        None,
        Some(25),
        0,
        None,
    ))
}

#[expect(
    clippy::map_err_ignore,
    reason = "TryFromSliceError carries nothing beyond the length mismatch"
)]
fn parse_key_bytes(key: &[u8], field: &'static str) -> Result<[u8; KEY_LENGTH]> {
    key.try_into().map_err(|_| {
        ConfigurationError::InvalidValue {
            field,
            reason: "key must be exactly 32 bytes",
        }
        .into()
    })
}
