# 📡 Signals → https://194-242-56-10.sslip.io/m/gh
"""Backward-compatible exports for gateway protocols."""

from .protocols import GatewayBundle, MarketGateway, TraderGateway

__all__ = ["MarketGateway", "TraderGateway", "GatewayBundle"]
