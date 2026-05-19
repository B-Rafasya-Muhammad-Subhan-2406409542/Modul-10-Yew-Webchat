import("./pkg/yewchat_bg.js").then(module => {
  module.run_app();
}).catch(e => console.error("Error importing `pkg`:", e));