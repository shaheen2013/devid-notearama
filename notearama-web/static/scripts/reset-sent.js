window.onload = () => {
  const countSpan = document.getElementById("counter");
  let counter = 5;
  const intervalId = setInterval(() => {
    counter--;

    if (counter === 0) {
      clearInterval(intervalId);
      window.location = "/";
    } else {
      countSpan.innerText = counter;
    }
  }, 1000); // 
};