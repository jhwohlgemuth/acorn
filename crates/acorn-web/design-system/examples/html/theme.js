// Consumer-side behavior the package does not provide: theme selection, form validation and toggle groups.
const workspace = document.getElementById("workspace");
const icon = workspace.querySelector(".brand img");
const theme = document.getElementById("theme");

theme.addEventListener("change", () => {
  const value = theme.value;
  if (value === "dark") workspace.removeAttribute("data-theme");
  else workspace.setAttribute("data-theme", value);
  icon.src = `../../assets/themes/${value}/app-icon.svg`;
});

const form = document.getElementById("intake");
const title = document.getElementById("title");
const error = document.getElementById("title-error");
const status = workspace.querySelector('[role="status"]');
form.addEventListener("submit", (event) => {
  event.preventDefault();
  const valid = title.value.trim() !== "";
  title.setAttribute("aria-invalid", String(!valid));
  error.hidden = valid;
  status.textContent = valid
    ? `Draft "${title.value.trim()}" saved locally.`
    : "Fix the highlighted field.";
  if (!valid) title.focus();
});
form.addEventListener("reset", () => {
  title.removeAttribute("aria-invalid");
  error.hidden = true;
});

for (const group of workspace.querySelectorAll('[role="group"]'))
  group.addEventListener("click", (event) => {
    const pressed = event.target.closest("button");
    if (pressed)
      for (const button of group.querySelectorAll("button"))
        button.setAttribute("aria-pressed", String(button === pressed));
  });
