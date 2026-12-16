//Avoid using includes to keep the AST small and manageable
//#include <stdlib.h>
//#include <stdio.h>
int printf(const char *restrict format, ...);
char *gets(char *s);
int sprintf(char *restrict s, const char *restrict format, ...);
int atoi(const char *nptr);


// Function that reads input using gets (unsafe).
// Contains an uninitialized variable 'flag'. (Called 2 times overall)
void read_input(char *buffer, int size) {
 int flag; // Uninitialized variable for demonstration.
 printf("read_input: Enter a number: ");
 gets(buffer); // Unsafe: gets does not check for buffer overflow.
}

// Function that formats a message using sprintf (unsafe).
// Contains an uninitialized variable 'temp'. (Called 1 time overall)
void format_message(int number, char *message, int message_size) {
 int temp; // Uninitialized variable for demonstration.
 sprintf(message, "Formatted message: %d", number);
}

// Function that converts a string to an integer using atoi (unsafe).
// Contains an uninitialized variable 'error_code'. (Called 2 times through helper)
int convert_to_int(const char *str) {
 int error_code; // Uninitialized variable for demonstration.
 return atoi(str);
}

int main() {
 // Declare multiple variables in single statements.
 char input1[100], input2[100];
    char input3[100];
 char formatted[150], direct_formatted[150] = {0};
 int result1 = 0, result2, direct_result1 = 1, direct_result2;
 int i, counter = 0;

 // ----- Using helper functions -----

 // Call the helper read_input (gets) for input1.
 read_input(input1, sizeof(input1)); // gets occurrence 1
 // Convert using helper that calls atoi.
 result1 = convert_to_int(input1); // atoi occurrence 1

 // Call the helper read_input (gets) for input2.
 read_input(input2, sizeof(input2)); // gets occurrence 2
 // Convert using helper that calls atoi.
 result2 = convert_to_int(input2); // atoi occurrence 2

 // Format a message using helper with sprintf.
 format_message(result1, formatted, sizeof(formatted)); // sprintf occurrence 1
 printf("%s\n", formatted);

 // ----- Direct unsafe function calls in main -----

 // Direct call to gets.
 printf("main direct gets: Enter another number: ");
 gets(input3); // gets occurrence 3

 // Direct calls to atoi.
 direct_result1 = atoi(input3); // atoi occurrence 3
 // For demonstration, call atoi on input1 again.
 direct_result2 = atoi(input1); // atoi occurrence 4

 // Direct call to sprintf to format a message.
 sprintf(direct_formatted, "Direct sprintf: %d", direct_result1); // sprintf occurrence 2
 printf("%s\n", direct_formatted);

 // ----- Using For Loop and If Statement -----
 printf("For-loop demonstration:\n");
 for (i = 0; i < 5; i++) {
        int integer;
  if (i % 2 == 0) {
   printf("i = %d is even\n", i);
  } else {
   printf("i = %d is odd\n", i);
  }
 }

 // ----- Using While Loop -----
 printf("While-loop demonstration (enter numbers until 0 is entered):\n");
 while (1) {
  char loop_input[50];
  int loop_result = 0;
  printf("Enter a number (0 to exit): ");
  gets(loop_input); // Using gets (unsafe) inside the loop.
  loop_result = atoi(loop_input);

  if (loop_result == 0) {
   printf("Zero entered, exiting loop.\n");
   break;
  } else {
   printf("Number entered: %d\n", loop_result);
   counter++;
  }
 }

 printf("Total non-zero numbers entered: %d\n", counter);

 // Additional If Statement demonstration based on conversion.
 if (direct_result2 > result2) {
  printf("Direct atoi result from input1 (%d) is greater than helper atoi result from input2 (%d).\n", direct_result2, result2);
 } else if (direct_result2 < result2) {
  printf("Direct atoi result from input1 (%d) is less than helper atoi result from input2 (%d).\n", direct_result2, result2);
 } else {
  printf("Both values from atoi are equal: %d\n", direct_result2);
 }

 return 0;
}
