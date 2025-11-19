function stripNonNumeric(input) {
  if (!input) {
    return "";
  }
  // Replace all non-numeric characters with an empty string
  return input.replace(/\D/g, ''); // \D matches any character that is not a digit
}

function validatePhone(input) {
    // Check if length is greater than 15
    if (!input) {
      return true;
    }

    if (input.length > 15) {
        return false;
    }

    // Check if the string contains only numeric characters using regex
    const regex = /^[0-9]+$/;
    return regex.test(input);
}

function validateAlphabeticNoSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z]+$/;
    return regex.test(input);
}

function validateAlphabeticWSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z\s]+$/;
    return regex.test(input);
}

function formatUSPhone(number) {
  if (number) {
    if (number.length === 10) {
      const output = ['('];

      for (i=0; i < number.length; i++) {
        if (i === 2) {
          output.push(...[number[i], ')', ' ']);
        } else if (i === 5) {
          output.push(...[number[i], '-']);
        } else {
          output.push(number[i]);
        }
      }
      return output.join('');
    }
    return number;
  }
  return number;
}


function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

const sendVerificationEmail = async () => {
  const csrfToken = getCookie("seasurfarama");
  const res = await fetch("/send-email-verification", {
    method: "POST",
    headers: { "SEASURF": csrfToken },
  });

  if (res.ok) {
    const body = await res.json();
    window.location = body.location;
  } else {
    const errVerify = document.getElementById("err-verify");
    if (errVerify) {
      const body = await res.json();
      errVerify.innerText = body.error;
    }
  }
}

const getStates = async () => {
  const res = await fetch("/static/json/countries-states-obj.min.json", {
    method: "GET",
    headers: { "Accept-Encoding": "gzip, br", },
  });

  if (res.ok) {
    const jsonObj = await res.json();
    return jsonObj;
  }
}

window.addEventListener("load", async () => {
  const verifyEmailButton = document.getElementById("verify-email");

  if (verifyEmailButton) {
    verifyEmailButton.addEventListener("click", (e) => {
      e.preventDefault();

      verifyEmailButton.innerHTML = `<div id="submit-loader" class="submit-loader-red">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
      sendVerificationEmail();
      verifyEmailButton.innerText = "Verify email";
    });
  }

  const statesByCountry = await getStates();

  const countries = document.getElementById("country");
  const states = document.getElementById("state");

  countries.addEventListener("change", () => {
    countries.blur();

    states.innerHTML = "";
    statesByCountry[countries.value]["states"].forEach((state, idx) => {
      const newOption = document.createElement('option');

      if (idx === 0) {
        newOption.classList.add("c-666");
      }
      newOption.classList.add("profile");
      newOption.value = state;
      newOption.textContent = state;

      states.appendChild(newOption);
    });

    states.removeAttribute("disabled");
  });

  countries.addEventListener("focusout", () => {
    countries.blur();
  });

  states.addEventListener("change", () => {
    states.blur();
  });


  // Listen for clicks anywhere on the document
  document.addEventListener("click", function (event) {
    // Check if the click happened outside of the select element
    if (!countries.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      countries.blur();  // This will reset the background color
    }

    if (!states.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      states.blur();  // This will reset the background color
    }
  });

  // Buttons
  const editButton = document.getElementById("profile-edit");
  const saveButton = document.getElementById("profile-save");
  const resetButton = document.getElementById("profile-reset");

  // Inputs
  const firstName = document.getElementById("first-name");
  const lastName = document.getElementById("last-name");
  const phone = document.getElementById("phone");
  const mobile = document.getElementById("mobile");
  const city = document.getElementById("city");

  // Labels
  const status = document.getElementById("status");

  // Errors
  const errFname = document.getElementById("err-fname");
  const errLname = document.getElementById("err-lname");
  const errPhone = document.getElementById("err-phone");
  const errMobile = document.getElementById("err-mobile");
  const errCountry = document.getElementById("err-country");
  const errState = document.getElementById("err-state");
  const errCity = document.getElementById("err-city");

  const originalValues = {
    firstName: firstName.value,
    lastName: lastName.value,
    phone: phone.value,
    mobile: mobile.value,
    country: countries.value,
    state: states.value,
    city: city.value,
  };

  phone.value = formatUSPhone(phone.value);
  mobile.value = formatUSPhone(mobile.value);

  editButton.addEventListener("click", (e) => {
    e.preventDefault();

    editButton.innerText = "Pending";
    editButton.setAttribute("disabled", "true");
    editButton.classList.add("editing");
    status.classList.remove("hidden");

    firstName.removeAttribute("readonly");
    lastName.removeAttribute("readonly");
    phone.removeAttribute("readonly");
    mobile.removeAttribute("readonly");
    city.removeAttribute("readonly");

    countries.removeAttribute("disabled");
    states.removeAttribute("disabled");


    saveButton.removeAttribute("disabled");
    resetButton.removeAttribute("disabled");
    saveButton.classList.remove("hidden");
    resetButton.classList.remove("hidden");
    saveButton.style.opacity = 1;
    resetButton.style.opacity = 1;
  });


  resetButton.addEventListener("click", (e) => {
    e.preventDefault();

    saveButton.setAttribute("disabled", "true");
    saveButton.classList.add("hidden");
    saveButton.style.opacity = 0;
    resetButton.setAttribute("disabled", "true");
    resetButton.classList.add("hidden");
    resetButton.style.opacity = 0;


    firstName.value = originalValues.firstName;
    lastName.value = originalValues.lastName;
    phone.value = formatUSPhone(originalValues.phone);
    mobile.value = formatUSPhone(originalValues.mobile);
    countries.value = originalValues.country;

    states.innerHTML = "";
    // Line below!
    if (statesByCountry[countries.value]) {
      statesByCountry[countries.value]["states"].forEach((state, idx) => {
        const newOption = document.createElement('option');

        if (idx === 0) {
          newOption.classList.add("c-666");
        }
        if (state === originalValues.state) {
          newOption.setAttribute("selected", "true");
          states.value = state;
        }
        newOption.classList.add("profile");
        newOption.value = state;
        newOption.textContent = state;

        states.appendChild(newOption);
      });
    } else {
      const newOption = document.createElement('option');
      newOption.classList.add("profile");
       newOption.textContent = "--Please choose a country first--";
       states.appendChild(newOption);
    }

    states.setAttribute("disabled", "true");
    countries.setAttribute("disabled", "true");

    city.value = originalValues.city;

    // Reset form errors
    errFname.innerText = "";
    errLname.innerText = "";
    errPhone.innerText = "";
    errMobile.innerText = "";
    errCity.innerText = "";

    // Re-apply attributes
    firstName.setAttribute("readonly", "true");
    lastName.setAttribute("readonly", "true");
    phone.setAttribute("readonly", "true");
    mobile.setAttribute("readonly", "true");
    city.setAttribute("readonly", "true");

    editButton.classList.remove("editing");
    editButton.classList.remove("failure");
    editButton.innerText = "Edit profile";
    editButton.removeAttribute("disabled");
    status.classList.add("hidden");
  });


  saveButton.addEventListener("click", async (e) => {
    e.preventDefault();

    // If no values have changed, we will not send a request.
    let isEmpty = true;

    const newFirstName = firstName.value === originalValues.firstName ? null : firstName.value;
    if (newFirstName) isEmpty = false;
    const newLastName = lastName.value === originalValues.lastName ? null : lastName.value;
    if (newLastName) isEmpty = false;
    const newPhone = stripNonNumeric(phone.value) === originalValues.phone ? null : stripNonNumeric(phone.value);
    if (newPhone) isEmpty = false;
    const newMobile = stripNonNumeric(mobile.value) === originalValues.mobile ? null : stripNonNumeric(mobile.value);
    if (newMobile) isEmpty = false;
    const newCountry = countries.value === originalValues.country ? null : countries.value;
    if (newCountry) isEmpty = false;
    const newState = states.value === originalValues.state ? null : states.value;
    if (newState) isEmpty = false;
    const newCity = city.value === originalValues.city ? null : city.value;
    if (newCity) isEmpty = false;

    if (isEmpty) {
      return
    }

    // Verify form values
    const body = {
      first_name: newFirstName, // 64
      last_name: newLastName, // 64
      phone: newPhone, // 15
      mobile: newMobile, // 15
      country: newCountry, // 96
      state: newState, // 96
      city: newCity, // 96
    };


    let allValid = true;

    if (!validateAlphabeticNoSpace(body.first_name, 64)) {
      allValid = false;
      errFname.innerText = "Invalid first name.";
    }

    if (!validateAlphabeticNoSpace(body.last_name, 64)) {
      allValid = false;
      errLname.innerText = "Invalid last name.";
    }

    if (!validatePhone(body.phone)) {
      allValid = false;
      errPhone.innerText = "Invalid phone number.";
    }

    if (!validatePhone(body.mobile)) {
      allValid = false;
      errMobile.innerText = "Invalid mobile number.";
    }

    // It should be impossible to select an invalid value for Country or State.

    if (!validateAlphabeticWSpace(body.city, 96)) {
      allValid = false;
      errCity.innerText = "Invalid city name.";
    }

    // We shall not submit form if we detect input errors.
    if (!allValid) {
      return
    }

    // Reset all errors which may have been populated from a previous form submission or attempted submission.
    errFname.innerText = "";
    errLname.innerText = "";
    errPhone.innerText = "";
    errMobile.innerText = "";
    errCity.innerText = "";

    // If form values are valid, proceed to submission.

    resetButton.setAttribute("disabled", "true");
    saveButton.setAttribute("disabled", "true");

    // Set Loading Spinner on submit button.
    saveButton.innerHTML = `<div id="submit-loader" class="submit-loader-green">
      <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
    </div>`;

    editButton.classList.remove("editing");
    editButton.innerText = "Processing";
    editButton.classList.add("sending");

    // Send request
    // updateProfile(body);
    const csrfToken = getCookie("seasurfarama");
    const res = await fetch("/profile", {
      method: "PUT",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken },
      body: JSON.stringify(body),
    });

    if (res.ok) {
      editButton.classList.remove("sending");
      editButton.innerText = "Success";
      editButton.classList.add("success");

      // Save and Reset buttons are disabled upon submission.
      saveButton.innerText = "Save";
      saveButton.setAttribute("disabled", "true");
      saveButton.classList.add("hidden");
      saveButton.style.opacity = 0;

      resetButton.setAttribute("disabled", "true");
      resetButton.classList.add("hidden");
      resetButton.style.opacity = 0;


      // Re-apply attributes
      firstName.setAttribute("readonly", "true");
      lastName.setAttribute("readonly", "true");
      phone.setAttribute("readonly", "true");
      mobile.setAttribute("readonly", "true");
      countries.setAttribute("disabled", "true");
      states.setAttribute("disabled", "true");
      city.setAttribute("readonly", "true");

      // Now that the values are successfully updated, we must update the originalValues object.
      if (body.first_name) {
        originalValues.firstName = body.first_name;
      }
      if (body.last_name) {
        originalValues.lastName = body.last_name;
      }
      if (body.phone) {
        originalValues.phone = body.phone;
        phone.value = body.phone;
      }
      if (body.mobile) {
        originalValues.mobile = body.mobile;
        mobile.value = body.mobile;
      }
      if (body.country) {
        originalValues.country = body.country;
      }
      if (body.state) {
        originalValues.state = body.state;
      }
      if (body.city) {
        originalValues.city = body.city;
      }

      phone.value = formatUSPhone(originalValues.phone);
      mobile.value = formatUSPhone(originalValues.mobile);
      
      setTimeout(() => {
        editButton.classList.remove("success");
        editButton.innerText = "Edit profile";
        editButton.removeAttribute("disabled");
      }, [3000]);
    } else {
      if (res.status === 500) {
        window.location = "/errors/500";
      }

      editButton.classList.remove("sending");
      editButton.innerText = "Failure";
      editButton.classList.add("failure");

      const body = await res.json();

      if (body.first_name) {
        errFname.innerText = body.first_name;
      }
      if (body.last_name) {
        errLname.innerText = body.last_name;
      }
      if (body.phone) {
        errPhone.innerText = body.phone;
      }
      if (body.mobile) {
        errMobile.innerText = body.mobile;
      }
      if (body.city) {
        errCity.innerText = body.city;
      }

      saveButton.innerText = "Save";
      saveButton.removeAttribute("disabled");
      resetButton.removeAttribute("disabled");
    }
  });

});
