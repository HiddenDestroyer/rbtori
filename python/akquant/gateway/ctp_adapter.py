# 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
"""Backward-compatible exports for CTP adapters."""

from .brokers.ctp.adapter import CTPMarketAdapter, CTPTraderAdapter

__all__ = ["CTPMarketAdapter", "CTPTraderAdapter"]
