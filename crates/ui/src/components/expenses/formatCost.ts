const PRECISE_THRESHOLD = 0.01;
const SMALLEST_DISPLAYED = 0.0001;

export function formatCost(amount: number): string {
  if (amount > 0 && amount < SMALLEST_DISPLAYED) return "<$0.0001";
  return amount >= PRECISE_THRESHOLD ? `$${amount.toFixed(2)}` : `$${amount.toFixed(4)}`;
}

export function formatRate(rate: number): string {
  if (rate === 0) return "$0";
  return rate >= PRECISE_THRESHOLD ? `$${rate.toFixed(3)}` : `$${rate.toFixed(4)}`;
}
