// Finding runs and counting them in Go: one filter over runs and their steps,
// then the same filter under an aggregate.
//
// The regions are read into the documentation at build time.
package main

import (
	"context"
	"fmt"

	mcpd "github.com/loruorg/mcpd/sdks/go"
)

func searchExample() {
	ctx := context.Background()
	m := mcpd.New(mcpd.WithProject("support"))

	// #region filter
	// Runs of paying customers that did not succeed, and called the refund tool.
	wanted := mcpd.AllOf(
		mcpd.Where("metadata.tier", mcpd.FilterOpIn, []string{"gold", "platinum"}),
		mcpd.NoneOf(mcpd.Where("outcome", mcpd.FilterOpEq, "succeeded")),
		mcpd.SomeSpan(mcpd.Where("entity_name", mcpd.FilterOpEq, "refund_order")),
	)

	found, err := m.QueryTraces(ctx, mcpd.TraceSearch{
		Filter: wanted, From: mcpd.Ptr("-7d"), Sort: mcpd.Ptr("cost"), Limit: mcpd.Ptr(uint32(20)),
	})
	if err != nil {
		panic(err)
	}
	for _, run := range found.Traces {
		fmt.Println(run.TraceID, run.Name)
	}
	// #endregion filter

	// #region analytics
	// The same runs per release: how many, and how slow, beside the week before.
	answer, err := m.QueryAnalytics(ctx, mcpd.AnalyticsQuery{
		Source: mcpd.QuerySourceTraces,
		Filter: wanted,
		From:   mcpd.Ptr("-7d"),
		Measures: []mcpd.Measure{
			{Agg: mcpd.AggregateFnCount},
			{Agg: mcpd.AggregateFnP95, Field: mcpd.Ptr("duration_ms"), Label: mcpd.Ptr("p95")},
		},
		GroupBy:         []string{"release"},
		ComparePrevious: mcpd.Ptr(true),
	})
	if err != nil {
		panic(err)
	}

	for _, row := range answer.Groups {
		fmt.Printf("%s %s %s\n", row.Group, row.Values, row.Previous)
	}
	// #endregion analytics

	_ = m.Shutdown(ctx)
}
