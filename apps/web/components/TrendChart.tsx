"use client";

import {
  ResponsiveContainer,
  LineChart,
  Line,
  XAxis,
  YAxis,
  Tooltip,
  CartesianGrid,
} from "recharts";
import { fmtCompact, fmtDate } from "@/lib/format";

export interface TrendPoint {
  date: string;
  value: number;
}

export default function TrendChart({
  data,
  color = "#c8492a",
  valueLabel = "Downloads",
}: {
  data: TrendPoint[];
  color?: string;
  valueLabel?: string;
}) {
  if (!data || data.length === 0) {
    return (
      <div className="card card-pad text-sm text-slate-500">
        No data to chart yet.
      </div>
    );
  }
  return (
    <div className="card card-pad">
      <div className="h-72 w-full">
        <ResponsiveContainer width="100%" height="100%">
          <LineChart data={data} margin={{ top: 8, right: 12, bottom: 0, left: 4 }}>
            <CartesianGrid stroke="#eef2f7" vertical={false} />
            <XAxis
              dataKey="date"
              tickFormatter={(d) => fmtDate(d)}
              tick={{ fontSize: 12, fill: "#94a3b8" }}
              tickLine={false}
              axisLine={{ stroke: "#e2e8f0" }}
              minTickGap={28}
            />
            <YAxis
              tickFormatter={(v) => fmtCompact(v as number)}
              tick={{ fontSize: 12, fill: "#94a3b8" }}
              tickLine={false}
              axisLine={false}
              width={48}
            />
            <Tooltip
              formatter={(v) => [fmtCompact(v as number), valueLabel]}
              labelFormatter={(d) => fmtDate(d as string)}
              contentStyle={{
                borderRadius: 8,
                border: "1px solid #e2e8f0",
                fontSize: 12,
              }}
            />
            <Line
              type="monotone"
              dataKey="value"
              stroke={color}
              strokeWidth={2}
              dot={false}
            />
          </LineChart>
        </ResponsiveContainer>
      </div>
    </div>
  );
}
