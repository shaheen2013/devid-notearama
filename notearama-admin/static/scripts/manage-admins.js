window.addEventListener("load", () => {
  const createAdminButton = document.getElementById("create-admin");

  if (createAdminButton) {
    createAdminButton.addEventListener("click", (e) => {
      e.preventDefault();
      window.location = "/admins/create";
    });
  }
});