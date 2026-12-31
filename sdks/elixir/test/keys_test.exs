defmodule Mcpd.KeysTest do
  # The environment is the process's, so these cannot run beside another test.
  use ExUnit.Case, async: false

  alias Mcpd.Config

  @signup %{
    "MCPD_API_KEY" => "ingest",
    "MCPD_READ_KEY" => "read",
    "MCPD_WRITE_KEY" => "write",
    "MCPD_EXECUTE_KEY" => "execute",
    "MCPD_WORKER_KEY" => "worker"
  }

  setup do
    before = Map.new(@signup, fn {name, _} -> {name, System.get_env(name)} end)
    System.put_env(@signup)
    on_exit(fn -> System.put_env(before) end)
  end

  test "each request carries the key of its scope" do
    config = Config.new(endpoint: "http://mcpd.test/")

    for {method, path, want} <- [
          {:post, "/v1/ingest", "ingest"},
          {:get, "/v1/api/traces?limit=1", "read"},
          {:post, "/v1/api/spans/query", "read"},
          {:post, "/v1/api/experiments", "write"},
          {:post, "/v1/api/experiments/exp-1/score", "write"},
          {:put, "/v1/api/prompts/a%2Fb/labels/production", "write"},
          {:post, "/v1/api/runs/run-1/cancel", "execute"},
          {:delete, "/v1/api/schedules/nightly", "execute"},
          {:post, "/v1/api/steps/lease-1/complete", "worker"},
          {:delete, "/v1/api/traces/abc", "ingest"}
        ] do
      assert Config.key_for(config, method, "http://mcpd.test" <> path) == want, "#{method} #{path}"
    end
  end

  test "a key in code beats the environment" do
    config = Config.new(api_key: "code", read_key: "mine")
    assert Config.key_for(config, :get, config.endpoint <> "/v1/api/traces") == "mine"
    assert Config.key_for(config, :post, config.endpoint <> "/v1/api/experiments") == "code"

    # The variable's own value, passed by hand, is still the variable's.
    config = Config.new(api_key: "ingest")
    assert Config.key_for(config, :get, config.endpoint <> "/v1/api/traces") == "read"
  end

  test "one key serves every scope that has none" do
    System.put_env(Map.new(@signup, fn {name, _} -> {name, nil} end))
    config = Config.new(api_key: "only")
    assert Config.key_for(config, :get, config.endpoint <> "/v1/api/traces") == "only"
    System.put_env("MCPD_READ_KEY", "")
    assert Config.key_for(Config.new(api_key: "only"), :get, config.endpoint <> "/v1/api/traces") == "only"
    assert Config.key_for(Config.new(), :get, "http://localhost:4317/v1/api/traces") == nil
  end
end
