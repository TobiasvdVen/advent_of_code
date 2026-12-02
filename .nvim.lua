local project_actions = require("project_actions")

local cargo_build = {
        name = "cargo_build",
        builder = function(params)
                return {
                        cmd = { "cargo", "build" },
                        name = "cargo_build",
                }
        end,
        desc = "cargo build",
}

local cargo_test = {
        name = "cargo_test",
        builder = function(params)
                return {
                        cmd = { "cargo", "test", "--", "--no-capture" },
                        name = "cargo_test",
                }
        end,
        desc = "cargo test",
}

local actions = {
        { key = "l", task = cargo_build },
        { key = "j", task = cargo_test },
}

project_actions.register(actions)
