window.addEventListener("load", () => {
  document.getElementById("back-link").addEventListener("click", function (e) {
    e.preventDefault();
    history.back();
  });
});